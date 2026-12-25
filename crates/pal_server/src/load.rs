//! What the machine had to do during self-play (see [`crate::crowd`]), against the limits in docs/ONLINE.md section 15.
use crate::hall::Hall;
use crate::post::Post;
use std::time::{Duration, Instant};

/// Never longer than this, whatever the start line says.
pub const MOST_MINUTES: u64 = 20;
const REPORT: u64 = 600;

pub struct Load {
    games: usize,
    begin: Instant,
    length: Duration,
    post: Option<Post>,
    /// Milliseconds of every tick since all matches were running for the first time.
    ticks: Vec<f32>,
    /// Sum of the people in matches over those ticks, and matches that have ended.
    people: u64,
    ended: u32,
    running: usize,
}

/// Megabytes of this program: now, and the most it ever had. Linux only; 0 elsewhere.
fn memory() -> [u64; 2] {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    ["VmRSS:", "VmHWM:"].map(|name| {
        let line = status.lines().find_map(|l| l.strip_prefix(name)).unwrap_or("");
        line.split_whitespace().next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0) / 1024
    })
}

impl Load {
    /// `post`: where the guard program looks for the result.
    pub fn new(games: usize, minutes: u64, post: Option<Post>) -> Load {
        let length = Duration::from_secs(minutes.clamp(1, MOST_MINUTES) * 60);
        Load { games, begin: Instant::now(), length, post, ticks: vec![], people: 0, ended: 0, running: 0 }
    }

    /// After every tick, with the milliseconds it took. True when the time is over; the result is then written.
    pub fn tick(&mut self, hall: &Hall, ms: f64) -> bool {
        let running = hall.rooms().count();
        self.ended += self.running.saturating_sub(running) as u32;
        self.running = running;
        if running == self.games || !self.ticks.is_empty() {
            self.ticks.push(ms as f32);
            self.people += hall.rooms().map(|r| r.seats.iter().filter(|s| s.here).count() as u64).sum::<u64>();
        }
        let over = self.begin.elapsed() >= self.length;
        if over || !self.ticks.is_empty() && self.ticks.len() as u64 % REPORT == 0 {
            let text = self.text(over);
            println!("{text}");
            if let Some(Err(e)) = self.post.as_ref().map(|p| p.load(&text)) {
                eprintln!("the result cannot be written: {e}")
            }
        }
        over
    }

    /// One line of JSON; only numbers in it.
    fn text(&self, over: bool) -> String {
        let mut sorted = self.ticks.clone();
        sorted.sort_by(f32::total_cmp);
        let at = |part: f64| sorted.get((sorted.len() as f64 * part) as usize).or(sorted.last()).copied().unwrap_or(0.0);
        let n = sorted.len().max(1) as f64;
        let mean = sorted.iter().map(|t| *t as f64).sum::<f64>() / n;
        let late = sorted.iter().filter(|t| **t > 16.6).count();
        let [now, most] = memory();
        format!(
            "{{\"done\":{},\"games\":{},\"seconds\":{:.0},\"players\":{:.1},\"ended\":{},\"mean\":{mean:.2},\"p99\":{:.2},\"p999\":{:.2},\"worst\":{:.1},\"late_per_1000\":{:.2},\"mb\":{now},\"mb_most\":{most}}}",
            over as u8, self.games, n / 60.0, self.people as f64 / n, self.ended, at(0.99), at(0.999), at(1.0), late as f64 * 1000.0 / n
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_what_it_was_given() {
        let mut load = Load::new(6, 500, None);
        assert_eq!(load.length, Duration::from_secs(MOST_MINUTES * 60), "never longer than allowed");
        load.ticks = (0..1000).map(|k| if k < 985 { 5.0 } else if k < 998 { 12.0 } else { 20.0 }).collect();
        let text = load.text(true);
        for part in ["\"done\":1", "\"p99\":12.00", "\"worst\":20.0", "\"late_per_1000\":2.00", "\"mean\":5.12"] {
            assert!(text.contains(part), "{part} in {text}")
        }
    }
}
