//! Command line. Everything QA needs works without a window.
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub enum Start { Transport, Ground, Air, Poi(String) }
#[derive(Clone, Debug)]
pub struct Opts {
    pub seed: Option<u64>, pub world_seed: u64, pub start: Start, pub time_scale: f32, pub bots: u32, pub skill: f32, pub autoplay: bool, pub play: bool,
    pub bench: Option<f32>, pub warmup: f32, pub script: Option<PathBuf>, pub shot: Option<String>, pub out: Option<PathBuf>, pub size: (u32, u32),
    pub mute: bool, pub fullscreen: Option<bool>, pub no_window: bool, pub no_cache: bool, pub clear_cache: bool, /// generate all cached assets, then exit
    pub bake: bool, pub verbose: bool, pub write_icon: Option<PathBuf>, pub exit_after: Option<f32>, pub matches: u32, /// second picture per shot: what each pixel is instead of its colour
    pub shot_mask: bool, /// check the controller path on this Mac, then exit
    pub pad_test: bool,
}
impl Default for Opts { fn default() -> Self { Opts { seed: None, world_seed: 1, start: Start::Transport, time_scale: 1.0, bots: 49, skill: 0.5, autoplay: false, play: false, bench: None, warmup: 4.0, script: None, shot: None, out: None, size: (1600, 1000), mute: false, fullscreen: None, no_window: false, no_cache: false, clear_cache: false, bake: false, verbose: false, write_icon: None, exit_after: None, shot_mask: false, pad_test: false, matches: 1 } } }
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
  --autoplay                            the AI plays the local player

Automation (no window unless --bench)
  --headless-shot <scenario> [--out x.png]   render one scenario; `--headless-shot list` names them; gate:<item> = the art gate set
  --shot-mask                           also write <name>.mask.png: people, leaves, houses, ground and sky in flat colours
  --script <file> [--out <dir>]         run scripted input with timed screenshots; exit code 1 if an `expect` fails
  --headless                            run --autoplay/--bench/--script without window or GPU present
  --bench <secs> [--warmup <secs>]      print frame/CPU/GPU p50/p95/p99 and dropped frames as JSON
  --matches <n>                         headless autoplay: play n matches back to back
  --exit-after <secs>                   quit after this much real time
  --size <w>x<h>                        image size / window size in pixels

Other
  --mute  --windowed  --fullscreen  --verbose  --no-cache  --clear-cache  --bake  --write-icon <dir>  --pad-test  --version  --help";

pub fn parse(args: &[String]) -> Result<Parsed, String> {
    let mut o = Opts::default(); let mut it = args.iter(); let mut headless = false;
    while let Some(a) = it.next() {
        let (key, inline) = match a.split_once('=') { Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())), _ => (a.as_str(), None) };
        let mut val = || inline.clone().or_else(|| it.next().cloned()).ok_or(format!("{key} needs a value"));
        fn num<T: std::str::FromStr>(k: &str, s: String) -> Result<T, String> { s.parse().map_err(|_| format!("{k}: '{s}' is not a valid number")) }
        match key {
            "--seed" => o.seed = Some(num(key, val()?)?), "--world-seed" => o.world_seed = num(key, val()?)?, "--bots" => o.bots = num::<u32>(key, val()?)?.clamp(1, 99), "--skill" => o.skill = num::<f32>(key, val()?)?.clamp(0.0, 1.0),
            "--time-scale" => { o.time_scale = num(key, val()?)?; if !(0.0..=64.0).contains(&o.time_scale) { return Err("--time-scale must be 0..64".into()) } }
            "--start" => o.start = match val()?.as_str() { "ground" => Start::Ground, "air" => Start::Air, "transport" => Start::Transport, s => Start::Poi(s.strip_prefix("poi=").ok_or(format!("--start: unknown place '{s}'"))?.into()) },
            "--autoplay" => { o.autoplay = true; o.play = true } "--play" => o.play = true,
            "--bench" => { o.bench = Some(num(key, val()?)?); o.play = true } "--warmup" => o.warmup = num(key, val()?)?,
            "--script" => { o.script = Some(val()?.into()); headless = true } "--headless-shot" => { o.shot = Some(val()?); headless = true } "--headless" | "--no-window" => headless = true,
            "--windowed-script" => o.script = Some(val()?.into()),
            "--out" => o.out = Some(val()?.into()), "--matches" => o.matches = num(key, val()?)?, "--exit-after" => o.exit_after = Some(num(key, val()?)?),
            "--size" => { let v = val()?; let (w, h) = v.split_once('x').ok_or("--size wants <w>x<h>")?; o.size = (num(key, w.into())?, num(key, h.into())?); if !(64..=7680).contains(&o.size.0) || !(64..=4320).contains(&o.size.1) { return Err("--size out of range".into()) } }
            "--shot-mask" => o.shot_mask = true, "--pad-test" => o.pad_test = true, "--mute" => o.mute = true, "--windowed" => o.fullscreen = Some(false), "--fullscreen" => o.fullscreen = Some(true), "--verbose" | "-v" => o.verbose = true,
            "--no-cache" => o.no_cache = true, "--clear-cache" => o.clear_cache = true, "--bake" => o.bake = true, "--write-icon" => o.write_icon = Some(val()?.into()),
            "--help" | "-h" => return Ok(Parsed::Text(USAGE.into())), "--version" => return Ok(Parsed::Text(format!("palisade {}", env!("CARGO_PKG_VERSION")))),
            k if k.starts_with("-psn") => {} // passed by Finder on old systems
            k => return Err(format!("unknown option '{k}'")),
        }
    }
    if o.shot.as_deref() == Some("list") { return Ok(Parsed::Text(crate::autorun::SCENARIOS.iter().map(|s| format!("{:<12} {}", s.0, s.1)).collect::<Vec<_>>().join("\n"))) }
    o.no_window = headless; Ok(Parsed::Run(Box::new(o)))
}
#[cfg(test)]
mod t { use super::*; fn p(s: &str) -> Result<Opts, String> { match parse(&s.split(' ').map(String::from).collect::<Vec<_>>())? { Parsed::Run(o) => Ok(*o), Parsed::Text(_) => Err("text".into()) } }
    #[test] fn parses() { let o = p("--start poi=Harbor --seed=7 --bench 10").unwrap(); assert_eq!(o.start, Start::Poi("Harbor".into())); assert_eq!(o.seed, Some(7)); assert!(o.play && !o.no_window); assert!(p("--start moon").is_err()); assert!(p("--seed x").is_err()); assert!(p("--script").is_err()); assert!(p("--headless-shot fight").unwrap().no_window) } }
