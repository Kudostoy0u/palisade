//! Measuring frames: one CSV line per frame for `measure` in scripts and for long `--bench` runs, and paired on/off tests of parts of the picture.
//! Nothing is averaged here; tools/perf_scenes.py does the statistics, so every percentile comes from single frames.
use crate::{game::{Game, Timing}, gfx::{self, FrameCost, Renderer}};
use pal_core::scene::FrameScene;
use pal_input::latency::{now, Probe};
use std::{fmt::Write as _, io::Write as _, path::{Path, PathBuf}, sync::mpsc, thread::JoinHandle};

/// Frames drawn before a measurement counts: they fill the history of the temporal passes and the GPU queue.
pub const SETTLE: usize = 12;
/// What only a run in a window knows. `order`: 0 = wait for the display inside `render`, 1 = before reading input. Times on the clock of Metal's `presentedTime`.
#[derive(Clone, Copy, Default)]
pub struct Shown { pub start: f64, pub order: u8, /// read back from the renderer: 1 = this picture was taken early, 0 = it was not, -1 = not drawn for the display
    pub took: i8, /// long enough after a change of order to compare
    pub steady: bool, pub focused: bool, pub occluded: bool, pub probe_us: f32 }
#[derive(Clone, Copy, Default)]
struct Row { id: u64, t: f32, wall_ms: f32, game: Timing, render_cpu: f32, draws: u32, tris: u64, scale: f32, people: [u32; 4], pieces: u32, alloc: [u64; 4], mem: f32, load: f32, heat: i32, win: Shown }
struct Batch { rows: Vec<Row>, costs: Vec<FrameCost>, shown: Vec<(u64, f64)> }
/// One measurement under way. The text is made and written on its own thread.
pub struct Rec { pub name: String, path: PathBuf, rows: Vec<Row>, costs: Vec<FrameCost>, shown: Vec<(u64, f64)>, mem: f32, load: f32, heat: i32, n: usize, tx: Option<mpsc::Sender<Batch>>, writer: Option<JoinHandle<Result<(), String>>> }
impl Rec {
    /// Writes `<dir>/<name>.csv`, without the first `skip` frames.
    pub fn new(name: &str, r: &mut Renderer, dir: &Path, skip: usize) -> Result<Rec, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?; let path = dir.join(format!("{name}.csv")); let bad = { let p = path.clone(); move |e: std::io::Error| format!("cannot write {}: {e}", p.display()) };
        let mut file = std::fs::File::create(&path).map_err(&bad)?; let (tx, rx) = mpsc::channel::<Batch>(); let mut left = skip;
        let writer = std::thread::Builder::new().name("frame-log".into()).spawn(move || { let mut s = header(); while let Ok(b) = rx.recv() { text(&b, &mut left, &mut s); file.write_all(s.as_bytes()).map_err(&bad)?; s.clear() } file.write_all(s.as_bytes()).map_err(&bad) }).map_err(|e| format!("frame log thread: {e}"))?;
        gfx::log_costs(r, true); Ok(Rec { name: name.into(), path, rows: Vec::with_capacity(8192), costs: vec![], shown: Vec::with_capacity(8192), mem: 0.0, load: 0.0, heat: 0, n: 0, tx: Some(tx), writer: Some(writer) })
    }
    /// Call right after a frame was handed to the GPU. `a`: `allocs()` before the game's work, before the renderer's, and after it.
    pub fn push(&mut self, g: &Game, r: &Renderer, wall_ms: f32, a: [[u64; 2]; 3], win: Shown) {
        if self.n % 60 == 0 { self.mem = crate::threads::rss_mb(); self.heat = gfx::thermal_state(); self.load = crate::threads::load() } self.n += 1;
        let st = r.stats(); let m = g.m.as_ref();
        self.rows.push(Row { id: gfx::frame_id(r), t: m.map_or(0.0, |m| m.sim.time), wall_ms, game: g.timing, render_cpu: st.cpu_ms, draws: st.draws, tris: st.tris, scale: st.scale, people: g.stage.people(g.last_cam.pos), pieces: m.map_or(0, |m| m.sim.build.pieces.len() as u32),
            alloc: [a[1][0] - a[0][0], a[1][1] - a[0][1], a[2][0] - a[1][0], a[2][1] - a[1][1]], mem: self.mem, load: self.load, heat: self.heat, win })
    }
    pub fn shown(&mut self, s: &[(u64, f64)]) { self.shown.extend_from_slice(s) }
    pub fn len(&self) -> usize { self.n }
    pub fn is_empty(&self) -> bool { self.n == 0 }
    /// Hand what is complete to the writer, without waiting for the GPU: a run that is stopped hard loses only what came after this.
    pub fn flush(&mut self, r: &mut Renderer) { self.costs.extend(gfx::ready_costs(r)); let end = self.costs.last().map_or(0, |c| c.id.saturating_sub(12)); self.send(end) }
    fn send(&mut self, end: u64) {
        fn cut<T>(v: &mut Vec<T>, k: usize) -> Vec<T> { let mut rest = Vec::with_capacity(8192); rest.extend(v.drain(k..)); std::mem::replace(v, rest) }
        let k = self.rows.partition_point(|x| x.id <= end); let rows = cut(&mut self.rows, k); let k = self.costs.partition_point(|x| x.id <= end); let costs = cut(&mut self.costs, k);
        let (shown, rest) = std::mem::take(&mut self.shown).into_iter().partition(|x| x.0 <= end); self.shown = rest; if let Some(t) = &self.tx { let _ = t.send(Batch { rows, costs, shown }); }
    }
    /// Waits for the GPU and for the file.
    pub fn save(mut self, r: &mut Renderer) -> Result<PathBuf, String> {
        self.costs.extend(gfx::take_costs(r)); gfx::log_costs(r, false); self.send(u64::MAX); self.tx = None; if let Some(w) = self.writer.take() { w.join().map_err(|_| "the frame log thread died".to_string())?? } Ok(self.path.clone())
    }
}
fn header() -> String {
    let mut s = String::from("frame,match_s,wall_ms,interval_ms,busy_ms,game_ms,ai_ms,sim_ms,ticks,anim_ms,scene_ms,fx_ms,ui_ms,posed,render_cpu_ms,draws,tris,scale,people15,people40,people100,people,pieces,allocs_game,bytes_game,allocs_render,bytes_render,mem_mb,load,heat,gpu_end,start,shown,order,took,steady,focused,occluded,probe_us");
    for k in 0..12 { let _ = write!(s, ",v{k}"); } for k in 0..12 { let _ = write!(s, ",f{k}"); } s.push('\n'); s
}
fn text(b: &Batch, skip: &mut usize, s: &mut String) {
    let shown: std::collections::HashMap<u64, f64> = b.shown.iter().copied().collect(); let mut costs = b.costs.iter().peekable();
    for w in &b.rows {
        while costs.next_if(|c| c.id < w.id).is_some() {} let c = costs.next_if(|c| c.id == w.id).copied().unwrap_or_default(); if *skip > 0 { *skip -= 1; continue } let (g, p, a, v) = (&w.game, w.people, w.alloc, &w.win);
        let _ = write!(s, "{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.3},{},{:.3},{},{},{:.3},{},{},{},{},{},{},{},{},{},{:.0},{:.1},{},{:.6},{:.6},{:.6},{},{},{},{},{},{:.1}", w.id, w.t, w.wall_ms, c.interval_ms, c.busy_ms, g.total_ms, g.ai_ms, g.sim_ms, g.ticks, g.anim_ms, g.scene_ms, g.fx_ms, g.ui_ms, g.posed, w.render_cpu, w.draws, w.tris, w.scale, p[0], p[1], p[2], p[3], w.pieces, a[0], a[1], a[2], a[3], w.mem, w.load, w.heat, c.end,
            v.start, shown.get(&w.id).copied().unwrap_or(-1.0), v.order, v.took, v.steady as u8, v.focused as u8, v.occluded as u8, v.probe_us);
        for v in c.vert.iter().chain(&c.frag) { let _ = write!(s, ",{v:.3}"); } s.push('\n')
    }
}
/// Sixty seconds of one order: what was wished, what really happened, and how long a picture took from reading the input to the display.
struct Block { want: u8, at: f32, frames: u32, switch: u32, early: u32, late: u32, /// longest frame of the ten right after the change, and of the rest
    first_ms: f32, rest_ms: f32, lag: Vec<f32> }
impl Block { fn real(&self) -> f32 { self.early as f32 / (self.early + self.late).max(1) as f32 } }
fn mid(v: &mut [f32], p: f32) -> f32 { if v.is_empty() { return -1.0 } v.sort_by(f32::total_cmp); v[((v.len() - 1) as f32 * p).round() as usize] }
/// The comparison counts only if both orders were really active and the times differ.
fn verdict(b: &mut [Block]) -> String {
    let none = |why: &str| format!("{{\"result\":\"not measured\",\"why\":\"{why}\"}}"); let shown: usize = b.iter().map(|b| b.lag.len()).sum();
    let Some(new) = b.iter().find(|b| b.want == 1 && b.frames > 0) else { return none("the new order never ran") }; if new.real() < 0.9 { return none("the first new block really ran in the old order") }
    if b.iter().any(|b| b.want == 0 && b.frames > 0 && b.real() > 0.01) { return none("an old block really ran in the new order") } if shown < 600 { return none("no picture times: nothing was shown on a display") }
    let mut t = [vec![], vec![]]; for b in b.iter() { t[b.want as usize & 1].extend_from_slice(&b.lag) } let (old, new) = (mid(&mut t[0], 0.5), mid(&mut t[1], 0.5)); if old < 0.0 || new < 0.0 { return none("one order has no picture times") }
    if (old - new).abs() < 1.0 { return none(&format!("no difference: read to picture {old:.2} ms old, {new:.2} ms new")) }
    format!("{{\"result\":\"measured\",\"read_to_picture_ms\":{{\"old_p50\":{old:.2},\"old_p95\":{:.2},\"new_p50\":{new:.2},\"new_p95\":{:.2}}}}}", mid(&mut t[0], 0.95), mid(&mut t[1], 0.95))
}
/// `--match-run DIR` in a window: one whole match with every frame on record and the two orders of waiting compared in turn.
pub struct MatchRun { pub rec: Rec, probes: [Probe; 2], dir: PathBuf, /// seconds of play so far, and when the order last changed
    pub t: f32, since: f32, pub order: u8, steady: bool, seen: u32, sent: u32, judged: bool, probe_us: f32, start: f64, /// why it ended
    pub end: &'static str, notes: Vec<String>, blocks: Vec<Block>, /// frames on their way to the display: number, when they read their input, block
    under_way: std::collections::VecDeque<(u64, f64, usize)> }
/// Old, new, new, old: whatever grows in the course of a match weighs on both alike.
const TURNS: [u8; 4] = [0, 1, 1, 0]; const TURN_SECS: f32 = 60.0;
/// Frames this soon (s) after a change of order do not count for the comparison.
const CHANGE: f32 = 2.0;
/// The run ends by itself after this many seconds of real time, loading included.
pub const HARD_STOP: f32 = 18.0 * 60.0;
/// Asked every frame, in the window and without one: must the run end now, and why? `secs` since the program started. For trials without a window the
/// limit can be shortened (`PAL_MATCH_STOP`) and Esc imitated (`PAL_MATCH_ESC`), both in seconds.
pub fn due(secs: f32) -> Option<&'static str> {
    static AT: std::sync::OnceLock<[f32; 2]> = std::sync::OnceLock::new(); let v = |k: &str, d: f32| std::env::var(k).ok().and_then(|s| s.parse::<f32>().ok()).unwrap_or(d);
    let [stop, esc] = *AT.get_or_init(|| [v("PAL_MATCH_STOP", HARD_STOP), v("PAL_MATCH_ESC", f32::MAX)]); if secs > esc { Some("stopped by hand") } else if secs > stop { Some("time") } else { None }
}
impl MatchRun {
    pub fn new(r: &mut Renderer, dir: &Path, wake: impl Fn() + Send + Clone + 'static) -> Result<MatchRun, String> { Ok(MatchRun { rec: Rec::new("match", r, dir, 0)?, probes: [Probe::start(wake.clone()), Probe::start(wake)], dir: dir.into(), t: 0.0, since: 0.0, order: 0, steady: false, seen: 0, sent: 0, judged: false, probe_us: 0.0, start: 0.0, end: "", notes: vec![], blocks: vec![], under_way: std::collections::VecDeque::with_capacity(64) }) }
    pub fn arrived(&mut self) { for p in &mut self.probes { p.arrived() } }
    /// Before the frame reads its input. False: the window is covered, so the numbers would be worthless.
    pub fn begin(&mut self, r: &mut Renderer, shown: &[(u64, f64)], playing: bool, dt: f32) -> bool {
        let t0 = std::time::Instant::now(); self.start = now(); self.rec.shown(shown); for (id, t) in shown { while self.under_way.front().is_some_and(|f| f.0 < *id) { self.under_way.pop_front(); } if self.under_way.front().is_some_and(|f| f.0 == *id) { if let (Some((_, at, b)), true) = (self.under_way.pop_front(), *t > 0.0) { if let Some(b) = self.blocks.get_mut(b) { b.lag.push(((*t - at) * 1e3) as f32) } } } } for p in &mut self.probes { for (id, t) in shown { p.presented(*id, *t) } }
        if playing || self.t > 0.0 { self.t += dt; let o = TURNS[(self.t / TURN_SECS) as usize % 4]; if (self.t / TURN_SECS) as u32 != ((self.t - dt) / TURN_SECS) as u32 || self.blocks.is_empty() { self.rec.flush(r); gfx::set_order(r, o == 1); self.blocks.push(Block { want: o, at: self.t, frames: 0, switch: 0, early: 0, late: 0, first_ms: 0.0, rest_ms: 0.0, lag: Vec::with_capacity(4096) }) }
            if o != self.order || self.notes.is_empty() { self.order = o; self.since = self.t; self.notes.push(format!("{{\"order\":{o},\"play_s\":{:.2},\"clock\":{:.4},\"frame\":{}}}", self.t, self.start, gfx::frame_id(r) + 1)); crate::info!("perf", "order {o} from {:.2} s of play", self.t) } }
        self.steady = self.t - self.since > CHANGE; for (i, p) in self.probes.iter_mut().enumerate() { p.read(self.steady && i == self.order as usize) } self.probe_us = t0.elapsed().as_secs_f32() * 1e6;
        if self.judged || self.t == 0.0 { return true } self.seen += shown.iter().filter(|s| s.1 > 0.0).count() as u32; self.sent += 1; if self.t < 10.0 { return true } self.judged = true; self.seen as f32 >= self.sent as f32 * 0.9
    }
    /// After the frame went to the GPU.
    pub fn done(&mut self, g: &Game, r: &Renderer, wall_ms: f32, a: [[u64; 2]; 3], focused: bool, occluded: bool) {
        let t0 = std::time::Instant::now(); let (on, took) = gfx::order_now(r); let k = self.blocks.len();
        if let Some(b) = self.blocks.last_mut() { b.frames += 1; if b.frames <= 10 { b.first_ms = b.first_ms.max(wall_ms) } else { b.rest_ms = b.rest_ms.max(wall_ms) } if self.steady { b.switch += on as u32; match took { Some(true) => b.early += 1, Some(false) => b.late += 1, None => {} } if self.under_way.len() > 60 { self.under_way.pop_front(); } self.under_way.push_back((gfx::frame_id(r), self.start, k - 1)) } }
        if self.steady { if let Some(p) = self.probes.get_mut(self.order as usize) { p.submitted(gfx::frame_id(r), g.timing.ticks, g.m.as_ref().map_or(1.0, |m| m.alpha), true) } } let us = self.probe_us + t0.elapsed().as_secs_f32() * 1e6;
        self.rec.push(g, r, wall_ms, a, Shown { start: self.start, order: self.order, took: took.map_or(-1, |t| t as i8), steady: self.steady, focused, occluded, probe_us: us })
    }
    /// Everything on disk: `match.csv` and `match.json`.
    pub fn save(mut self, r: &mut Renderer, refresh_ms: f32, size: (u32, u32)) -> Result<PathBuf, String> {
        let last = gfx::order_now(r).0; gfx::set_order(r, false); let cmp = verdict(&mut self.blocks); println!("INPUT ORDER {cmp}");
        let bl: Vec<String> = self.blocks.iter_mut().map(|b| format!("{{\"wished\":\"{}\",\"play_s\":{:.2},\"frames\":{},\"steady_frames\":{},\"really_early\":{:.4},\"switch_on\":{},\"shown\":{},\"read_to_picture_p50\":{:.2},\"read_to_picture_p95\":{:.2},\"longest_of_first_10_ms\":{:.2},\"longest_after_ms\":{:.2}}}", ["old", "new"][b.want as usize & 1], b.at, b.frames, b.early + b.late, b.real(), b.switch, b.lag.len(), mid(&mut b.lag, 0.5), mid(&mut b.lag, 0.95), b.first_ms, b.rest_ms)).collect();
        let js = format!("{{\"input_order\":{cmp},\"blocks\":[{}],\"switch_at_end\":{last},\"end\":\"{}\",\"play_s\":{:.1},\"frames\":{},\"width\":{},\"height\":{},\"refresh_ms\":{refresh_ms:.3},\"shown_first_10s\":[{},{}],\"changes\":[{}],\"old\":{},\"new\":{}}}\n", bl.join(","), self.end, self.t, self.rec.len(), size.0, size.1, self.seen, self.sent, self.notes.join(","), self.probes[0].json(), self.probes[1].json());
        let p = self.dir.join("match.json"); let j = std::fs::write(&p, js).map_err(|e| format!("cannot write {}: {e}", p.display())); let c = self.rec.save(r)?; j.map(|_| c)
    }
}
/// `ab NAME A B [ROUNDS]` and `cost NAME [ROUNDS]`: the same frozen scene in alternating blocks, one or both with parts left out (bits of `gfx::PARTS`).
/// Neighbouring blocks share whatever else the Mac is doing, so their difference is trustworthy when single numbers are not.
#[derive(Clone, Debug)]
pub struct Job { pub name: String, pub pairs: Vec<(String, u32, u32)>, pub rounds: usize }
/// The shadow schedule repeats after this many frames. A block is one turn thrown away and then `KEEP` turns.
const TURN: usize = 8; const KEEP: usize = 3;
/// GPU time (ms) of a block: the quickest of the frames at the same place in the schedule, averaged over the schedule. Other programs only ever make a frame slower.
fn block(r: &mut Renderer, s: &FrameScene, w: u32, h: u32, scale: f32, parts: u32) -> f64 {
    gfx::leave_out(r, parts); gfx::log_costs(r, true); for _ in 0..TURN * (KEEP + 1) { gfx::draw_fixed(r, s, w, h, scale) } let mut best = [f64::MAX; TURN];
    for c in gfx::take_costs(r).iter().skip(TURN) { let b = &mut best[c.id as usize % TURN]; *b = b.min(c.busy_ms as f64) } let v: Vec<f64> = best.into_iter().filter(|b| *b < f64::MAX).collect(); v.iter().sum::<f64>() / v.len().max(1) as f64
}
pub fn compare(r: &mut Renderer, s: &FrameScene, (w, h): (u32, u32), scale: f32, j: &Job) {
    let mut s = s.clone(); for i in &mut s.instances { i.1.prev = i.1.xform } for i in &mut s.skinned { i.inst.prev = i.inst.xform } s.prev_bones = s.bones.clone(); s.cut = true; gfx::draw_fixed(r, &s, w, h, scale); s.cut = false; for _ in 0..30 { gfx::draw_fixed(r, &s, w, h, scale) }
    // Each round draws everything whole, then every variant, then whole again, in an order that turns round by round: a slow drift cancels out.
    let n = j.pairs.len(); let mut whole: Vec<Vec<f64>> = vec![vec![]; n]; let mut saved = whole.clone();
    for k in 0..j.rounds.max(2) { for q in 0..n { let i = if k % 2 == 0 { q } else { n - 1 - q }; let (_, a, b) = &j.pairs[i]; let x = block(r, &s, w, h, scale, *a); let y = block(r, &s, w, h, scale, *b); let z = block(r, &s, w, h, scale, *a); whole[i].push((x + z) * 0.5); saved[i].push((x + z) * 0.5 - y) } }
    for (i, (what, a, b)) in j.pairs.iter().enumerate() {
        let (va, d) = (&mut whole[i], &mut saved[i]); d.sort_by(f64::total_cmp); va.sort_by(f64::total_cmp); let n = d.len(); let q = |v: &[f64], p: f64| v[((n - 1) as f64 * p).round() as usize];
        println!("AB {{\"scene\":\"{}\",\"part\":\"{what}\",\"a\":{a},\"b\":{b},\"rounds\":{n},\"gpu_ms\":{:.3},\"saved_ms\":{:.3},\"saved_min\":{:.3},\"saved_max\":{:.3}}}", j.name, q(va, 0.5), q(d, 0.5), q(d, 0.0), q(d, 1.0));
    }
    gfx::leave_out(r, 0); gfx::log_costs(r, false);
}
/// Heap allocations of the whole process so far: (calls, bytes). Always 0 unless built with `--features count_alloc`.
#[cfg(feature = "count_alloc")]
pub fn allocs() -> [u64; 2] { use std::sync::atomic::Ordering::Relaxed; [counting::N.load(Relaxed), counting::B.load(Relaxed)] }
#[cfg(not(feature = "count_alloc"))]
pub fn allocs() -> [u64; 2] { [0; 2] }
#[cfg(feature = "count_alloc")]
mod counting {
    use std::{alloc::{GlobalAlloc, Layout, System}, sync::atomic::{AtomicU64, Ordering::Relaxed}};
    pub static N: AtomicU64 = AtomicU64::new(0); pub static B: AtomicU64 = AtomicU64::new(0);
    struct Counting;
    // SAFETY: every call goes to the system allocator unchanged.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 { N.fetch_add(1, Relaxed); B.fetch_add(l.size() as u64, Relaxed); unsafe { System.alloc(l) } }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { N.fetch_add(1, Relaxed); B.fetch_add(l.size() as u64, Relaxed); unsafe { System.alloc_zeroed(l) } }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { N.fetch_add(1, Relaxed); B.fetch_add(n as u64, Relaxed); unsafe { System.realloc(p, l, n) } }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } }
    }
    #[global_allocator] static A: Counting = Counting;
}
