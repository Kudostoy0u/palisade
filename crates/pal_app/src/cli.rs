//! Command line. Everything QA needs works without a window.
use crate::connect::replay::Replay;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub enum Start { Transport, Ground, Air, Poi(String) }
#[derive(Clone, Debug)]
pub struct Opts { /// solo, duo, trio, squad; None = the last one chosen
    pub mode: Option<pal_core::MatchMode>,
    pub seed: Option<u64>, pub world_seed: u64, pub start: Start, pub time_scale: f32, pub bots: u32, pub skill: f32, pub autoplay: bool, pub play: bool,
    pub bench: Option<f32>, pub warmup: f32, pub script: Option<PathBuf>, pub shot: Option<String>, pub out: Option<PathBuf>, pub size: (u32, u32),
    pub mute: bool, pub fullscreen: Option<bool>, pub no_window: bool, pub no_cache: bool, pub clear_cache: bool, /// generate all cached assets, then exit
    pub bake: bool, pub content_list: bool, /// only says which island this program has: a server lets in who has the same (`online::island_number`)
    pub island_number: bool, pub verbose: bool, pub write_icon: Option<PathBuf>, pub exit_after: Option<f32>, pub matches: u32, /// second picture per shot: what each pixel is instead of its colour
    /// scripts: draw every frame once and in order, history kept; `shot` and `film` keep that very frame instead of 40 repeats of one moment
    pub film: bool, pub shot_mask: bool, /// headless matches: draw 1.5 s out of every 10 s back to back and measure the GPU
    pub performance: bool, pub gpu: bool, /// internal scale of `measure`, `ab` and `cost` in scripts
    pub scale: f32, /// one whole match with every frame on record, see perf.rs
    pub match_run: Option<PathBuf>, /// check the controller path on this Mac, then exit
    pub pad_test: bool, /// headless: write the sound of the pictures here
    pub sound: Option<PathBuf>, /// --bots or --skill was given: it goes before the player's own choice
    pub bots_given: bool, pub skill_given: bool, /// graphics level of an automated run
    pub level: Option<pal_core::Level>, /// play on this server; only this machine so far
    pub join: Option<crate::connect::online::Join>, /// parties and friends through this server; only this machine so far
    pub lobby: Option<pal_net::road::Place>, /// overrides the saved name
    pub name: Option<String>, /// a bad line for tests: see `Join::line`
    pub line: [f32; 3], /// party and friends without a server, one of `pal_core::rehearsal::SCENES`
    pub friends_demo: Option<String>, /// a script stands in for a person: settings, hints and the mark of a run are kept as in a real game
    pub as_player: bool,
}
impl Opts {
    /// Nobody plays: a script, a benchmark or a picture run.
    pub fn automated(&self) -> bool { self.autoplay || self.script.is_some() || self.bench.is_some() || self.shot.is_some() || self.match_run.is_some() }
    /// The strength of the opponents comes from the command line, not from the player's profile: scripted runs, unless they try the game out as a player.
    pub fn skill_fixed(&self) -> bool { self.skill_given || self.automated() && !self.as_player }
    /// What this run changes is kept, and it is reported if it ends badly.
    pub fn person(&self) -> bool { self.as_player || !self.no_window && !self.automated() }
}
impl Default for Opts { fn default() -> Self { Opts { seed: None, world_seed: 1, start: Start::Transport, time_scale: 1.0, bots: 49, skill: 0.5, autoplay: false, content_list: false, island_number: false, play: false, bench: None, warmup: 4.0, script: None, shot: None, out: None, size: (1600, 1000), mute: false, fullscreen: None, no_window: false, no_cache: false, clear_cache: false, bake: false, verbose: false, write_icon: None, exit_after: None, film: false, shot_mask: false, performance: false, gpu: false, scale: 0.80, match_run: None, pad_test: false, sound: None, bots_given: false, mode: None, skill_given: false, level: None, join: None, lobby: None, name: None, line: [0.0; 3], friends_demo: None, as_player: false, matches: 1 } } }
pub enum Parsed { Run(Box<Opts>), Text(String) }

pub const USAGE: &str = "\
PALISADE
  palisade [options]                    open the game

Match
  --play                                skip the menu, start a match
  --seed <n>                            match seed (default: random)
  --world-seed <n>                      island seed (default 1)
  --start ground|air|poi=<name>         where the player begins (default: aboard the Courier)
  --bots <n>  --skill <0..1>            opponents (default 49, 0.5)
  --time-scale <x>                      simulation speed
  --join 127.0.0.1:<port> [--name <n>]  play on a server running on this Mac
  --lobby 127.0.0.1:<port>              parties and friends through a server running on this Mac
  --keys <file>               with --lobby: the server is a public one, these are its keys (the file `door` that it writes)
  --friends-demo <scene>      party and friends without a server, for pictures: alone, uninvited, waking, new, duo, full, guest, lost, asked, wants, chat, down
  --keep-match <file>         with --join, for tests: keep the match as this program receives it
  --show-match <file>         show a kept match again, without a server
  --line <ms>,<ms>,<percent>  with --join or --lobby, for tests: round trip, jitter each way, lost packets
  --autoplay                            the AI plays the local player

Automation (no window unless --bench)
  --headless-shot <scenario> [--out x.png]   render one scenario; `--headless-shot list` names them; gate:<item> = the art gate set
  --shot-mask                           also write <name>.mask.png: people, leaves, houses, ground and sky in flat colours
  --mode <solo|duo|trio|squad>          team size, instead of the one chosen on the home screen
  --script <file> [--out <dir>]         run scripted input with timed screenshots; exit code 1 if an `expect` fails
  --headless                            run --autoplay/--bench/--script without window or GPU present
  --bench <secs> [--warmup <secs>]      print frame/CPU/GPU p50/p95/p99 and dropped frames as JSON
  --sound <file>                        with --script: the sound of the pictures, raw f32 stereo 48 kHz (one picture = 1/60 s)
  --matches <n>                         headless autoplay: play n matches back to back
  --performance                         reduce GPU cost during matches for this launch only
  --gpu                                 headless autoplay: also draw 1.5 s of every 10 s back to back, without a window, and report GPU time
  --exit-after <secs>                   quit after this much real time
  --match-run <dir>                     the AI plays one match, fullscreen, every frame goes to <dir>/match.csv; Esc or Cmd-Q ends it, 18 minutes at most.
                                        With --headless: the same without a window, frames back to back
  --scale <x>                           internal scale for measurements in scripts (default 0.80)
  --size <w>x<h>                        image size / window size in pixels
  --as-player                           a script stands in for a person: keeps settings, hints and crash reports (needs PALISADE_HOME)
  --level low|medium|high|ultra         graphics level of this run, not stored

Other
  --mute  --windowed  --fullscreen  --verbose  --no-cache  --clear-cache  --bake  --content-list  --island-number  --write-icon <dir>  --pad-test  --version  --help";

pub fn parse(args: &[String]) -> Result<Parsed, String> {
    let mut o = Opts::default(); let mut it = args.iter(); let mut headless = false; let mut server = None; let mut name = None; let mut line = [0.0; 3]; let mut replay = Replay::No; let mut keys = None;
    while let Some(a) = it.next() {
        let (key, inline) = match a.split_once('=') { Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())), _ => (a.as_str(), None) };
        let mut val = || inline.clone().or_else(|| it.next().cloned()).ok_or(format!("{key} needs a value"));
        fn num<T: std::str::FromStr>(k: &str, s: String) -> Result<T, String> { s.parse().map_err(|_| format!("{k}: '{s}' is not a valid number")) }
        match key {
            "--seed" => o.seed = Some(num(key, val()?)?), "--world-seed" => o.world_seed = num(key, val()?)?, "--bots" => { o.bots = num::<u32>(key, val()?)?.clamp(1, 99); o.bots_given = true } "--skill" => { o.skill = num::<f32>(key, val()?)?.clamp(0.0, 1.0); o.skill_given = true }
            "--mode" => { let v = val()?; o.mode = Some(pal_core::MatchMode::parse(&v).ok_or(format!("--mode: '{v}' is not solo, duo, trio or squad"))?) }
            "--level" => { let v = val()?; o.level = Some(pal_core::Level::ALL.into_iter().find(|l| l.label().eq_ignore_ascii_case(&v)).ok_or(format!("--level: '{v}' is not low, medium, high or ultra"))?); o.scale = o.level.map_or(o.scale, |l| l.scale()) }
            "--time-scale" => { o.time_scale = num(key, val()?)?; if !(0.0..=64.0).contains(&o.time_scale) { return Err("--time-scale must be 0..64".into()) } }
            "--start" => o.start = match val()?.as_str() { "ground" => Start::Ground, "air" => Start::Air, "transport" => Start::Transport, s => Start::Poi(s.strip_prefix("poi=").ok_or(format!("--start: unknown place '{s}'"))?.into()) },
            "--autoplay" => { o.autoplay = true; o.play = true } "--play" => o.play = true,
            "--bench" => { o.bench = Some(num(key, val()?)?); o.play = true } "--warmup" => o.warmup = num(key, val()?)?,
            "--script" => { o.script = Some(val()?.into()); headless = true } "--headless-shot" => { o.shot = Some(val()?); headless = true } "--headless" | "--no-window" => headless = true,
            "--keep-match" => replay = Replay::Keep(val()?.into()), "--show-match" => { replay = Replay::Show(val()?.into()); server.get_or_insert(std::net::SocketAddr::from(([127, 0, 0, 1], 0))); }
            "--line" => { let v = val()?; let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect(); let [d, u, l] = n[..] else { return Err("--line: three numbers such as 120,10,2".into()) }; line = [d / 2000.0, u / 1000.0, l / 100.0] }
            "--join" => server = Some(num::<std::net::SocketAddr>(key, val()?)?), "--name" => name = Some(pal_net::clean_name(&val()?).ok_or("--name: 2 to 16 letters")?), "--lobby" => o.lobby = Some(num::<std::net::SocketAddr>(key, val()?)?.into()),
            "--as-player" => if std::env::var_os("PALISADE_HOME").is_some() { o.as_player = true } else { return Err("--as-player: set PALISADE_HOME to a folder for trying out first".into()) },
            "--friends-demo" => { let s = val()?; if !pal_core::rehearsal::SCENES.contains(&s.as_str()) { return Err(format!("--friends-demo: one of {}", pal_core::rehearsal::SCENES.join(", "))) } o.friends_demo = Some(s) }
            "--keys" => { let f = val()?; keys = Some(std::fs::read_to_string(&f).ok().and_then(|t| crate::connect::wake::door(&t)).ok_or(format!("--keys: no keys in {f}"))?) }
            "--windowed-script" => o.script = Some(val()?.into()),
            "--out" => o.out = Some(val()?.into()), "--matches" => o.matches = num(key, val()?)?, "--exit-after" => o.exit_after = Some(num(key, val()?)?),
            "--size" => { let v = val()?; let (w, h) = v.split_once('x').ok_or("--size wants <w>x<h>")?; o.size = (num(key, w.into())?, num(key, h.into())?); if !(64..=7680).contains(&o.size.0) || !(64..=4320).contains(&o.size.1) { return Err("--size out of range".into()) } }
            "--scale" => o.scale = num::<f32>(key, val()?)?.clamp(0.34, 1.0), "--match-run" => { o.match_run = Some(val()?.into()); o.autoplay = true; o.play = true; o.fullscreen.get_or_insert(true); } "--shot-mask" => o.shot_mask = true, "--film" => o.film = true, "--performance" => o.performance = true, "--gpu" => { o.gpu = true; headless = true } "--pad-test" => o.pad_test = true, "--sound" => o.sound = Some(val()?.into()), "--mute" => o.mute = true, "--windowed" => o.fullscreen = Some(false), "--fullscreen" => o.fullscreen = Some(true), "--verbose" | "-v" => o.verbose = true,
            "--no-cache" => o.no_cache = true, "--clear-cache" => o.clear_cache = true, "--bake" => o.bake = true, "--content-list" => o.content_list = true, "--island-number" => { o.island_number = true; headless = true } "--write-icon" => o.write_icon = Some(val()?.into()),
            "--help" | "-h" => return Ok(Parsed::Text(USAGE.into())), "--version" => return Ok(Parsed::Text(format!("palisade {}", env!("CARGO_PKG_VERSION")))),
            k if k.starts_with("-psn") => {} // passed by Finder on old systems
            k => return Err(format!("unknown option '{k}'")),
        }
    }
    if o.shot.as_deref() == Some("list") { return Ok(Parsed::Text(crate::autorun::SCENARIOS.iter().map(|s| format!("{:<12} {}", s.0, s.1)).collect::<Vec<_>>().join("\n"))) }
    if o.autoplay && server.is_some() { return Err("--join and --autoplay exclude each other".into()) }
    if let Some(k) = keys { o.lobby.as_mut().ok_or("--keys needs --lobby")?.keys = Some(k) }
    o.join = server.map(|server| crate::connect::online::Join { server: server.into(), name: name.clone().unwrap_or("Surveyor".into()), key: Default::default(), line, replay }); o.name = name; o.line = line; o.no_window = headless; Ok(Parsed::Run(Box::new(o)))
}
#[cfg(test)]
mod t { use super::*; fn p(s: &str) -> Result<Opts, String> { match parse(&s.split(' ').map(String::from).collect::<Vec<_>>())? { Parsed::Run(o) => Ok(*o), Parsed::Text(_) => Err("text".into()) } }
    #[test] fn parses() { let o = p("--start poi=Harbor --seed=7 --bench 10").unwrap(); assert_eq!(o.start, Start::Poi("Harbor".into())); assert_eq!(o.seed, Some(7)); assert!(o.play && !o.no_window); assert!(p("--start moon").is_err()); assert!(p("--seed x").is_err()); assert!(p("--script").is_err()); assert!(p("--headless-shot fight").unwrap().no_window) }
    #[test] fn only_a_player_gets_the_newcomers_rule() {
        let o = |auto: bool, player: bool, given: bool| Opts { autoplay: auto, as_player: player, skill_given: given, ..Opts::default() }.skill_fixed();
        assert!(!o(false, false, false) && !o(true, true, false), "somebody plays, or a script in his place"); assert!(o(true, false, false), "measured runs keep the strength of the command line"); assert!(o(false, false, true) && o(true, true, true));
    }
}
