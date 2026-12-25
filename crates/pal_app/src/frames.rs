//! How smooth the game is on the player's own machine, written into the log during play.
//!
//! Every [`SECTION`] seconds, and whenever the screen changes, one line sums up the frames since the last one. A frame longer
//! than [`LONG_MS`] gets a line of its own that says where its time went, at most one a second. Nothing here waits, touches a file
//! or allocates in a normal frame; `log.rs` writes on its own thread. Start reading at [`Frames::next`].
use crate::game::Timing;
use pal_core::glam::Vec3;
use std::time::Instant;

/// Seconds that one summary line covers.
const SECTION: f32 = 10.0;
/// A section shorter than this says nothing worth a line, seconds.
const SHORTEST: f32 = 1.0;
/// Frames longer than this are explained one by one, milliseconds.
const LONG_MS: f32 = 50.0;
/// Seconds between two such explanations.
const PAUSE: f32 = 1.0;
/// A frame is late when it took this many display periods: the picture before it was shown twice.
const LATE: f32 = 1.5;

/// What the main thread and the process used so far. The difference over one frame tells a busy game from a sleeping one.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Used {
    /// Processor time of the main thread, milliseconds.
    pub cpu_ms: f32,
    /// Memory pages that had to come back from the disk, whole process.
    pub page_ins: u64,
    /// Memory pages that were mapped anew, whole process.
    pub faults: u64,
    /// How often another program or thread was given the processor instead, whole process.
    pub switches: u64,
}

impl Used {
    pub fn now() -> Used {
        // SAFETY: getrusage fills one zeroed structure owned by this frame.
        let r = unsafe {
            let mut r: libc::rusage = std::mem::zeroed();
            libc::getrusage(libc::RUSAGE_SELF, &mut r);
            r
        };
        Used {
            cpu_ms: crate::threads::cpu_ms(),
            page_ins: r.ru_majflt as u64,
            faults: r.ru_minflt as u64,
            switches: r.ru_nivcsw as u64,
        }
    }

    fn since(self, before: Used) -> Used {
        Used {
            cpu_ms: self.cpu_ms - before.cpu_ms,
            page_ins: self.page_ins.saturating_sub(before.page_ins),
            faults: self.faults.saturating_sub(before.faults),
            switches: self.switches.saturating_sub(before.switches),
        }
    }
}

/// What one frame did, known at its end.
#[derive(Clone, Copy, Default, Debug)]
pub struct Did {
    /// Name of the screen, and whether the window was covered or another program was in front.
    pub screen: &'static str,
    pub away: bool,
    pub timing: Timing,
    /// The renderer's own work on the processor, milliseconds.
    pub render_ms: f32,
    /// The graphics chip's time for a frame, smoothed, milliseconds.
    pub gpu_ms: f32,
    pub scale: f32,
    pub tris: u64,
    /// Where the camera is.
    pub at: Vec3,
    /// How long the display shows one picture, milliseconds.
    pub refresh_ms: f32,
}

#[derive(Default)]
pub struct Frames {
    /// Start of the frame that is under way.
    begun: Option<(Instant, Used)>,
    last: Did,
    ms: Vec<f32>,
    gpu: Vec<f32>,
    late: u32,
    seconds: f32,
    /// Sum over the section.
    used: Used,
    smallest_scale: f32,
    quiet: f32,
    last_present: Option<f64>,
    intervals: Vec<f32>,
    missed: usize,
}

impl Frames {
    // Metal reports zero for a drawable that was never displayed. Keep these
    // separate from CPU frame intervals so a steady update rate cannot hide judder.
    pub fn presented(&mut self, shown: Vec<(u64, f64)>) {
        for (_, stamp) in shown {
            if stamp <= 0.0 { self.missed += 1; continue }
            if let Some(prev) = self.last_present {
                if stamp <= prev { continue }
                self.intervals.push(((stamp - prev) * 1000.0) as f32);
            }
            self.last_present = Some(stamp);
        }
    }

    /// Call at the start of every frame, with what the frame before it did. The time between two calls is the frame's length:
    /// it holds the game, the drawing and all waiting.
    pub fn next(&mut self, did: Did) {
        let (now, used) = (Instant::now(), Used::now());
        let Some((then, before)) = self.begun.replace((now, used)) else { return };
        for line in self.count(now.duration_since(then).as_secs_f32() * 1e3, used.since(before), did).into_iter().flatten() {
            crate::info!("frames", "{line}");
        }
    }

    /// The first line is the summary of a finished section, the second a long frame's story.
    fn count(&mut self, ms: f32, used: Used, did: Did) -> [Option<String>; 2] {
        let ended = did.screen != self.last.screen || did.away != self.last.away || self.seconds >= SECTION;
        let summary = if ended { self.finish() } else { None };
        if self.ms.is_empty() {
            self.smallest_scale = did.scale;
        }
        self.ms.push(ms);
        self.gpu.push(did.gpu_ms);
        self.late += (ms > did.refresh_ms * LATE) as u32;
        self.seconds += ms / 1e3;
        self.used.cpu_ms += used.cpu_ms;
        self.used.page_ins += used.page_ins;
        self.used.faults += used.faults;
        self.used.switches += used.switches;
        self.smallest_scale = self.smallest_scale.min(did.scale);
        self.last = did;
        self.quiet -= ms / 1e3;
        let tell = ms > LONG_MS && self.quiet <= 0.0;
        if tell {
            self.quiet = PAUSE;
        }
        [summary, tell.then(|| story(ms, used, &did))]
    }

    /// Ends the section and starts an empty one.
    fn finish(&mut self) -> Option<String> {
        let (n, d) = (self.ms.len(), self.last);
        let line = (self.seconds >= SHORTEST && n > 0).then(|| {
            self.ms.sort_by(f32::total_cmp);
            self.gpu.sort_by(f32::total_cmp);
            let of = |v: &[f32], p: f32| v.get(((n as f32 * p) as usize).min(n - 1)).copied().unwrap_or(0.0);
            // The hundredth part of the frames that took longest, as a rate: the "1 % low".
            let slow = &self.ms[n - n.div_ceil(100)..];
            let low = 1e3 * slow.len() as f32 / slow.iter().sum::<f32>().max(1e-3);
            format!(
                "{}{} {:.1} s: {n} frames, ms p50 {:.1} p90 {:.1} p95 {:.1} p99 {:.1} longest {:.1}, 1 % low {low:.0} fps, late {:.2} %; \
                 graphics chip ms p50 {:.1} p95 {:.1}; scale {:.2} (lowest {:.2}), {} triangles; main thread {:.1} ms a frame, \
                 {} page-ins, {} switches; memory {:.0} MB, heat {}, load {:.1}; at {:.0} {:.0} {:.0}",
                d.screen,
                if d.away { " (away)" } else { "" },
                self.seconds,
                of(&self.ms, 0.5),
                of(&self.ms, 0.9),
                of(&self.ms, 0.95),
                of(&self.ms, 0.99),
                self.ms[n - 1],
                100.0 * self.late as f32 / n as f32,
                of(&self.gpu, 0.5),
                of(&self.gpu, 0.95),
                d.scale,
                self.smallest_scale,
                d.tris,
                self.used.cpu_ms / n as f32,
                self.used.page_ins,
                self.used.switches,
                crate::threads::rss_mb(),
                crate::gfx::thermal_state(),
                crate::threads::load(),
                d.at.x,
                d.at.y,
                d.at.z,
            )
        });
        if line.is_some() && !self.intervals.is_empty() {
            self.intervals.sort_by(f32::total_cmp);
            let n = self.intervals.len();
            crate::info!("display", "{}: {n} presentations, interval ms p50 {:.2} p95 {:.2} max {:.2}, {} not shown",
                d.screen, self.intervals[n / 2], self.intervals[n * 95 / 100], self.intervals[n - 1], self.missed);
        }
        self.intervals.clear();
        self.missed = 0;
        self.ms.clear();
        self.gpu.clear();
        (self.late, self.seconds, self.used) = (0, 0.0, Used::default());
        line
    }
}

/// Where the time of one long frame went.
fn story(ms: f32, used: Used, d: &Did) -> String {
    let t = &d.timing;
    // What neither the game nor the drawing claims: waiting for the display, or a thread that was not allowed to run.
    let rest = (ms - t.total_ms - d.render_ms).max(0.0);
    format!(
        "long frame {ms:.1} ms in {}{}: game {:.1} (bots {:.1}, rules {:.1} in {} ticks, people {:.1}, scene {:.1}, effects {:.1}, \
         screen {:.1}), drawing {:.1}, waiting {rest:.1}; main thread ran {:.1} ms, {} page-ins, {} new pages, {} switches; \
         graphics chip {:.1} ms; at {:.0} {:.0} {:.0}",
        d.screen,
        if d.away { " (away)" } else { "" },
        t.total_ms,
        t.ai_ms,
        t.sim_ms,
        t.ticks,
        t.anim_ms,
        t.scene_ms,
        t.fx_ms,
        t.ui_ms,
        d.render_ms,
        used.cpu_ms,
        used.page_ins,
        used.faults,
        used.switches,
        d.gpu_ms,
        d.at.x,
        d.at.y,
        d.at.z,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn did(screen: &'static str) -> Did {
        Did { screen, refresh_ms: 16.67, scale: 0.67, ..Did::default() }
    }

    #[test]
    fn a_section_is_ten_seconds() {
        let mut f = Frames::default();
        let mut lines = vec![];
        for k in 0..1250 {
            let ms = if k % 100 == 99 { 33.0 } else { 16.0 };
            lines.extend(f.count(ms, Used::default(), did("Playing")).into_iter().flatten());
        }
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].starts_with("Playing 10.0 s: 6"), "{}", lines[0]);
        assert!(lines[0].contains("p50 16.0 p90 16.0 p95 16.0"), "{}", lines[0]);
        assert!(lines[0].contains("longest 33.0"), "{}", lines[0]);
        assert!(lines[0].contains("late 0.9") || lines[0].contains("late 1.0"), "{}", lines[0]);
    }

    #[test]
    fn another_screen_ends_the_section() {
        let mut f = Frames::default();
        for _ in 0..100 {
            assert_eq!(f.count(16.0, Used::default(), did("Loading")), [None, None]);
        }
        let [line, _] = f.count(16.0, Used::default(), did("Playing"));
        assert!(line.is_some_and(|l| l.starts_with("Loading 1.6 s: 100 frames")));
        // half a second in the next screen is not worth a line
        for _ in 0..30 {
            f.count(16.0, Used::default(), did("Playing"));
        }
        assert_eq!(f.count(16.0, Used::default(), did("Paused")), [None, None]);
    }

    #[test]
    fn a_long_frame_is_told_once_a_second() {
        let mut f = Frames::default();
        let slow = Did { timing: Timing { total_ms: 12.0, ai_ms: 8.0, ..Timing::default() }, render_ms: 5.0, ..did("Playing") };
        let used = Used { cpu_ms: 15.0, page_ins: 340, faults: 2, switches: 3 };
        let [_, line] = f.count(80.0, used, slow);
        let line = line.unwrap_or_default();
        assert!(line.starts_with("long frame 80.0 ms in Playing: game 12.0 (bots 8.0"), "{line}");
        assert!(line.contains("waiting 63.0; main thread ran 15.0 ms, 340 page-ins"), "{line}");
        assert_eq!(f.count(80.0, used, slow)[1], None);
        (0..60).for_each(|_| assert_eq!(f.count(16.0, Used::default(), did("Playing"))[1], None));
        assert!(f.count(80.0, used, slow)[1].is_some());
    }

    #[test]
    fn using_time_shows() {
        let a = Used::now();
        let mut x = 1u64;
        while Used::now().since(a).cpu_ms < 2.0 {
            x = x.wrapping_mul(31).wrapping_add(7);
        }
        assert!(x != 0 && Used::now().since(a).cpu_ms >= 2.0);
    }
}
