//! The real game content through the renderer. Needs the cache written by examples/bake.rs.
//! cargo run -p pal_render --features content --example island -- [list | poi names... | air | hero | street | bench | all]
#[cfg(not(target_os = "macos"))] fn main() {}
#[cfg(target_os = "macos")] fn main() { if let Err(e) = imp::run() { eprintln!("island: {e}"); std::process::exit(1) } }
#[cfg(target_os = "macos")] #[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
#[cfg(target_os = "macos")] #[allow(dead_code)] mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root
#[cfg(target_os = "macos")]
mod imp {
use pal_core::{math::*, scene::*, skeleton::*, *};
use pal_render::*;
use std::{path::Path, sync::Arc, time::Instant};

fn cam(eye: Vec3, at: Vec3, fov: f32) -> Camera { let (y, p) = dir_to_yaw_pitch((at - eye).normalize()); Camera { pos: eye, rot: look_rot(y, p), fov_y: fov, near: 0.08 } }
fn report(n: &str, s: &RenderStats) { print!("{n}: gpu {:.2} ms cpu {:.2} ms draws {} tris {:.2}M |", s.gpu_ms, s.cpu_ms, s.draws, s.tris as f64 / 1e6); for (n, t) in PASS_NAMES.iter().zip(s.passes) { print!(" {n} {t:.2}") } println!() }
// ---- look check: docs/ADVISOR.md gap 2 as numbers, on the pixels each target names ----
fn lab(p: [u8; 4]) -> [f32; 3] { let f = |v: u8| { let c = v as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }; let (r, g, b) = (f(p[0]), f(p[1]), f(p[2])); let k = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (x, y, z) = (k((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047), k(0.2126 * r + 0.7152 * g + 0.0722 * b), k((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883)); [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)] }
fn med(v: &mut Vec<f32>) -> Option<f32> { if v.len() < 1500 { return None } let m = v.len() / 2; v.sort_by(f32::total_cmp); Some(v[m]) }
/// Prints one line per target and returns how many miss.
fn judge(name: &str, im: &Image, mk: &Image) -> u32 {
    let (mut gl, mut gc, mut gh, mut under, mut rl, mut rs, mut me, mut bg) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]); let (mut dark, mut n) = (0u32, 0u32); let (mut yl, mut ys) = (vec![], vec![]); let lum = |l: f32| if l > 8.0 { ((l + 16.0) / 116.0).powi(3) } else { l / 903.3 }; let w = im.w as usize; let is = |i: usize, v: f32| (mk.px[i][0] as f32 / 255.0 - v).abs() < 0.04; let man = |i: usize| mk.px[i][0] > 235;
    for i in 0..im.px.len().min(mk.px.len()) { let c = lab(im.px[i]); let lit = mk.px[i][1] as f32 / 255.0; n += 1; dark += (c[0] < 12.0) as u32;
        if (is(i, 0.8) || is(i, 0.6)) && lit > 0.45 && c[1] < 0.0 { gl.push(c[0]); gc.push(c[1].hypot(c[2])); gh.push(c[2].atan2(c[1]).to_degrees()) }
        if is(i, 0.8) || is(i, 0.6) { if lit > 0.45 { yl.push(lum(c[0])) } else if lit < 0.03 { ys.push(lum(c[0])) } }
        if is(i, 0.4) && lit < 0.12 { under.push(c[0]) } if is(i, 0.5) { if lit > 0.35 { rl.push(c[0]) } else if lit < 0.05 { rs.push(c[0]) } }
        if man(i) { me.push(c[0]) } else if [i.wrapping_sub(14), i + 14, i.wrapping_sub(14 * w)].iter().any(|k| *k < mk.px.len() && man(*k)) { bg.push(c[0]) } }
    let mut bad = 0; let mut say = |what: &str, v: Option<f32>, lo: f32, hi: f32| if let Some(v) = v { let ok = v >= lo && v <= hi; bad += !ok as u32; print!("  {}{what} {v:.1}", if ok { "" } else { "MISS " }) };
    print!("look {name}:"); say("grass L", med(&mut gl), 64.0, 69.0); say("grass C", med(&mut gc), 68.0, 200.0); say("crown shade L", med(&mut under), 32.0, 60.0); if let (Some(a), Some(b)) = (med(&mut yl), med(&mut ys)) { say("ground shade/sun %", Some(100.0 * b / a), 28.0, 50.0) } say("dark %", Some(dark as f32 * 100.0 / n.max(1) as f32), 0.0, 1.0);
    if let (Some(a), Some(b)) = (med(&mut rl), med(&mut rs)) { say("rock shade/lit", Some(b / a), 0.65, 0.80) } if let (Some(a), Some(b)) = (med(&mut me), med(&mut bg)) { say("person vs ground dL", Some((a - b).abs()), 20.0, 100.0) }
    if gh.len() > 1500 { gh.sort_by(f32::total_cmp); print!("  (grass hue spread {:.0} deg)", gh[gh.len() * 9 / 10] - gh[gh.len() / 10]) } println!(); bad
}
/// Snapshot written by bake.rs: look-dev needs one consistent set, not the newest texture source.
fn materials(p: &Path) -> Option<pal_core::material::MaterialTextures> { let b = std::fs::read(p).ok()?; let u = |i: usize| b.get(i..i + 4).and_then(|s| s.try_into().ok()).map(u32::from_le_bytes); let n = u64::from_le_bytes(b.get(12..20)?.try_into().ok()?) as usize; Some(pal_core::material::MaterialTextures { size: u(0)?, layers: u(4)?, mips: u(8)?, albedo: b.get(20..20 + n)?.to_vec(), nrm: b.get(20 + n..)?.to_vec() }) }
struct Set { bad: u32, r: Renderer, reg: MeshRegistry, w: Arc<WorldData>, anims: Vec<pal_character::Animator> }
impl Set {
    fn g(&self, p: Vec2) -> Vec3 { vec3(p.x, self.w.terrain.hf.height(p.x, p.y), p.y) }
    /// Actors standing or running in front of the camera; `f` is the frame number at 60 Hz.
    fn scene(&mut self, c: Camera, at: &[(Vec2, f32, f32)], f: u32) -> FrameScene {
        let w = self.w.clone(); let g = |p: Vec2| vec3(p.x, w.terrain.hf.height(p.x, p.y), p.y); let dt = 1.0 / 60.0; let mut s = FrameScene { cam: c, time: 20.0 + f as f32 * dt, dt, cut: f == 0, ..Default::default() };
        for (i, (p, yaw, speed)) in at.iter().enumerate() {
            let dir = Quat::from_rotation_y(*yaw) * Vec3::NEG_Z; let pos = |k: f32| { let q = *p + vec2(dir.x, dir.z) * *speed * k * dt; Mat4::from_translation(g(q)) * Mat4::from_rotation_y(*yaw) };
            let kind = [ItemKind::ALL[1], ItemKind::ALL[3], ItemKind::ALL[2]][i % 3]; let inp = AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, *speed), yaw: *yaw, hold: Hold::Rifle, sprint: *speed > 6.5, ..Default::default() };
            while self.anims.len() <= i { self.anims.push(pal_character::Animator::new()) } let a = &mut self.anims[i]; for _ in 0..if f == 0 { 40 } else { 1 } { a.update(&inp, dt, 0, &|_, _| 0.0) }
            let Some(m) = self.reg.get(&format!("outfit/{}", i % pal_character::OUTFITS as usize)) else { continue }; let base = s.bones.len() as u32; s.bones.extend_from_slice(&a.palette); s.prev_bones.extend_from_slice(&a.prev_palette);
            let mut n = Instance::new(pos(f as f32)); n.prev = pos(f as f32 - 1.0); s.skinned.push(SkinnedInstance { mesh: m, inst: n, bone_base: base, bone_count: JN as u32 });
            if let Some(g) = self.reg.get(kind.mesh_name()) { let mut n = Instance::new(pos(f as f32) * a.weapon_xform()); n.prev = n.xform; s.instances.push((g, n)) }
        } s
    }
    fn shot(&mut self, name: &str, c: Camera, at: &[(Vec2, f32, f32)]) { let s = self.scene(c, at, 0); let im = self.r.capture(&s, 1600, 1040); if let Err(e) = im.save_png(format!("shots/pal_render/isl_{name}.png")) { println!("  {e}") } report(name, &self.r.stats()); if !name.starts_with("room") && !name.starts_with("snow") && name != "air" { self.r.mask = true; let mk = self.r.capture(&s, 1600, 1040); self.r.mask = false; if let Err(e) = mk.save_png(format!("shots/pal_render/mask_{name}.png")) { println!("  {e}") } self.bad += judge(name, &im, &mk) } if let Some(e) = self.r.last_error.take() { println!("  ERROR {e}") } }
}
/// GPU load of the whole machine as the driver reports it (0..100), to know who else was drawing.
fn gpu_busy() -> i32 { std::process::Command::new("ioreg").args(["-r", "-d", "1", "-c", "IOAccelerator"]).output().ok().and_then(|o| { let t = String::from_utf8_lossy(&o.stdout).to_string(); let k = t.find("\"Device Utilization %\"=")? + 23; t[k..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok() }).unwrap_or(-1) }
/// Waits up to two minutes for others to leave the GPU alone (three samples under 20 %); returns the last reading. Rows with more are not valid.
fn wait_quiet() -> i32 { let (mut ok, mut v) = (0, -1); for _ in 0..240 { std::thread::sleep(std::time::Duration::from_millis(500)); v = gpu_busy(); ok = if v < 20 { ok + 1 } else { 0 }; if ok >= 3 { break } } v }
/// Fixed scales, three views, back to back (GPU at full clock) and paced to 60 Hz (the governor may slow it down).
fn bench(s: &mut Set, base: Vec2, fwd: Vec2, side: Vec2, party: &[(Vec2, f32, f32)], full: bool) {
    let q = |v: &mut Vec<f32>, k: f32| { v.sort_by(f32::total_cmp); v.get((v.len() as f32 * k) as usize).copied().unwrap_or(0.0) };
    let idle: Vec<i32> = (0..6).map(|_| { std::thread::sleep(std::time::Duration::from_millis(400)); gpu_busy() }).collect(); println!("GPU use by others before the run, %: {idle:?}");
    println!("| view | scale | pacing | gpu p50 | gpu p95 | cpu p50 | {} | tris M |", PASS_NAMES.join(" | "));
    for (n, h, dn) in [("street", 2.1f32, 1.6f32), ("town roof", 26.0, 0.0), ("fight", 2.1, 1.2)] { for (scale, paced) in if full { vec![(0.48f32, false), (0.48, true), (0.67, false), (0.67, true), (1.0, false), (1.0, true)] } else { vec![(0.67, false); 3] } {
        let st = s.r.settings(); st.dynamic = false; st.scale = scale; let (mut g, mut c, mut p, mut tris) = (vec![], vec![], vec![vec![]; 12], 0); let others = wait_quiet();
        for f in 0..210u32 { let t = Instant::now(); let b = base + side * f as f32 * 0.05; let e = s.g(b) + Vec3::Y * h; let to = s.g(b + fwd * 40.0) + Vec3::Y * dn; let mut sc = s.scene(cam(e, to, 0.95), party, f);
            if n == "fight" { sc.storm = Some(StormViz { center: base - fwd * 260.0, radius: 420.0, active: true }); for (i, (a, _, _)) in party.iter().enumerate() { let o = s.g(*a) + Vec3::Y * 1.3; sc.lights.push(PointLight { pos: o, radius: 6.0, color: vec3(9.0, 6.0, 3.0) }); for k in 0..60 { let r = |m: u32| (((k * 7919 + i as u32 * 104729 + m * 31337) % 1000) as f32 / 1000.0 - 0.5) * 2.0; sc.particles.push(Particle { pos: (o + vec3(r(1) * 1.6, r(2) + 0.6, r(3) * 1.6)).into(), size: 0.9 + r(4) * 0.5, color: [0.7, 0.68, 0.64, 0.35], stretch: [0.0; 3], rot: r(5) * 3.0, sprite: k % 8, additive: 0.0, lit: 1.0, soft: 0.5 }) } } }
            s.r.render_offscreen(&sc, 2560, 1664); if paced { if let Some(d) = std::time::Duration::from_micros(16667).checked_sub(t.elapsed()) { std::thread::sleep(d) } }
            if f >= 60 { let st = s.r.stats(); g.push(st.gpu_ms); c.push(st.cpu_ms); tris = st.tris; for i in 0..12 { p[i].push(st.passes[i]) } } }
        print!("| {n} | {scale:.2} | {} | {:.2} | {:.2} | {:.2} |", if paced { "60 Hz" } else { "free" }, q(&mut g, 0.5), q(&mut g, 0.95), q(&mut c, 0.5)); for v in &mut p { print!(" {:.2} |", q(v, 0.5)) } println!(" {:.2} | others before % {others}", tris as f64 / 1e6) } }
}
/// Both upscalers at 0.67 under a walking, turning camera, scored against a supersampled still of the last frame (peak signal to noise, dB; higher is better).
fn upscalers(s: &mut Set, base: Vec2, fwd: Vec2, side: Vec2, party: &[(Vec2, f32, f32)]) {
    let (w, h) = (1280u32, 832u32); let shot = |s: &mut Set, f: u32| { let k = f as f32 / 60.0; let e = s.g(base + side * k * 5.0) + Vec3::Y * 2.1; let to = s.g(base + fwd * 12.0 + side * k * 9.0) + Vec3::Y * 1.6; s.scene(cam(e, to, 0.95), party, f) }; const N: u32 = 48;
    let keep = s.r.settings().scale; s.r.settings().dynamic = false; let mut last = None; for f in 0..=N { last = Some(shot(s, f)) } let Some(end) = last else { return };
    s.r.settings().scale = 1.0; let big = s.r.capture(&end, w * 2, h * 2); s.r.mask = true; let mk = s.r.capture(&end, w, h); s.r.mask = false; let mut truth = Image::new(w, h);
    for y in 0..h { for x in 0..w { let mut a = [0u32; 3]; for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let p = big.px[((y * 2 + j) * w * 2 + x * 2 + i) as usize]; for c in 0..3 { a[c] += p[c] as u32 } } truth.px[(y * w + x) as usize] = [(a[0] / 4) as u8, (a[1] / 4) as u8, (a[2] / 4) as u8, 255] } }
    let _ = truth.save_png("shots/pal_render/up_truth.png"); s.r.settings().scale = 0.67; println!("| upscaler | all | grass | leaves | houses, fences | people |");
    for (n, fx) in [("metalfx", true), ("ours", false)] { s.r.use_metalfx(fx); for f in 0..=N { let sc = shot(s, f); s.r.render_offscreen(&sc, w, h) } let im = s.r.read_offscreen(); let _ = im.save_png(format!("shots/pal_render/up_{n}.png"));
        let db = |id: Option<f32>| { let (mut e, mut k) = (0f64, 0u32); for i in 0..im.px.len() { if id.map_or(true, |v| (mk.px[i][0] as f32 / 255.0 - v).abs() < 0.04) { for c in 0..3 { e += (im.px[i][c] as f64 - truth.px[i][c] as f64).powi(2) } k += 3 } } if k == 0 { 0.0 } else { 10.0 * (65025.0 / (e / k as f64).max(1e-6)).log10() } };
        println!("| {n} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} |", db(None), db(Some(0.8)), db(Some(0.4)), db(Some(0.2)), db(Some(1.0))) }
    s.r.use_metalfx(true); s.r.settings().scale = keep;
}
pub fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect(); let d = Path::new("shots/pal_render/cache"); let t = Instant::now(); let miss = "run examples/bake.rs on the build box first";
    let reg = MeshRegistry::load(&d.join("meshes.bin")).ok_or(miss)?; let w = Arc::new(super::world_cache::load(&d.join("world.bin"), &reg).ok_or(miss)?);
    if args.iter().any(|a| a == "list") { for p in &w.pois { println!("{} {:.0},{:.0} r {:.0} {}", p.name, p.pos.x, p.pos.y, p.radius, p.named) } return Ok(()) }
    let mats = materials(&d.join("mats_base.bin")).ok_or(miss)?; let hi = materials(&d.join("mats_hi.bin")).ok_or(miss)?; let slot = std::fs::read(d.join("mats_slot.bin")).map_err(|_| miss)?; let (_, atlas) = pal_fx::Fx::new(); let t1 = t.elapsed().as_secs_f32(); let one = Image::new(8, 8);
    let mut r = Renderer::new(&RenderInit { reg: &reg, materials: &mats, fx_atlas: &atlas, font: (8, 8, &[0u8; 64]), icons: &one, items: &one })?; r.set_materials(&hi, &mats, &slot)?; let t2 = Instant::now(); r.set_world(w.clone());
    println!("load {t1:.1} s, Renderer::new {:.0} ms, set_world {:.0} ms, {} meshes, {} objects", r.init_ms, t2.elapsed().as_secs_f32() * 1e3, reg.meshes.len(), w.objects.len()); r.settings().dynamic = false; let mut s = Set { bad: 0, r, reg, w: w.clone(), anims: vec![] };
    let all = args.is_empty() || args.iter().any(|a| a == "all"); let want = |n: &str| all || args.iter().any(|a| a == n);
    let home = w.pois.iter().filter(|p| p.named).max_by(|a, b| a.radius.total_cmp(&b.radius)).ok_or("no places")?.clone();
    if want("air") { s.shot("air", cam(vec3(-500.0, 420.0, 900.0), vec3(0.0, 0.0, -50.0), 0.95), &[]) }
    for p in w.pois.iter().filter(|p| p.named) { let k: String = p.name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect(); if want(&k) { let e = s.g(p.pos + vec2(0.55, 0.83) * (p.radius + 25.0)) + Vec3::Y * 24.0; let to = s.g(p.pos) + Vec3::Y * 3.0; s.shot(&k, cam(e, to, 0.9), &[]) } }
    let base = home.pos + vec2(0.45, 0.89) * home.radius * 0.9; let fwd = (home.pos - base).normalize(); let side = vec2(-fwd.y, fwd.x); let yaw = (-fwd.x).atan2(-fwd.y); let party = [(base + fwd * 3.6 - side * 0.4, yaw + 0.2, 0.0), (base + fwd * 7.0 + side * 2.6, yaw + 2.6, 0.0), (base + fwd * 11.0 - side * 3.4, yaw + 1.3, 5.2)];
    if want("street") { let e = s.g(base) + Vec3::Y * 2.1; let to = s.g(base + fwd * 12.0) + Vec3::Y * 1.6; s.shot("street", cam(e, to, 0.95), &party) }
    if want("hero") { let q = party[1].0; let e = s.g(q + (base - q).normalize() * 2.3) + Vec3::Y * 1.5; let to = s.g(q) + Vec3::Y * 1.05; s.shot("hero", cam(e, to, 0.75), &party) }
    // the same kinds of place the game's own screenshot script picks: a river bank, open snow, a furnished room
    let hf = &w.terrain.hf; let grid = |step: f32| { let ext = (hf.n - 1) as f32 * hf.spacing; let k = (ext / step) as i32; (0..k * k).map(move |i| vec2((i % k) as f32, (i / k) as f32) * step + hf.origin) }; let h = |p: Vec2| hf.height(p.x, p.y);
    let ang = |k: i32, n: i32| Vec2::from_angle(k as f32 * std::f32::consts::TAU / n as f32); let stand = |p: Vec2, d: Vec2| { let y = (-d.x).atan2(-d.y); vec![(p, y + 0.1, 0.0)] };
    if want("coast") { if let Some(p) = grid(24.0).filter(|p| h(*p) > 0.6 && h(*p) < 3.0).max_by(|a, b| { let f = |p: Vec2| { let sea = (0..16).filter(|k| h(p + ang(*k, 16) * 30.0) < -0.5).count() as f32; hf.normal(p.x, p.y).y - (sea - 6.0).abs() }; f(*a).total_cmp(&f(*b)) }) {
        let d = (0..32).map(|k| ang(k, 32)).filter(|v| h(p + *v * 40.0) < -0.5).sum::<Vec2>().normalize_or(Vec2::X).rotate(vec2(0.86, 0.5)); let e = s.g(p - d * 3.4) + Vec3::Y * 2.0; s.shot("coast", cam(e, s.g(p) + vec3(d.x * 20.0, 1.0, d.y * 20.0), 0.95), &stand(p, d)) } }
    if want("snow") { let n = hf.n; if let Some(p) = grid(24.0).max_by(|a, b| { let f = |p: Vec2| { let c = ((p - hf.origin) / hf.spacing).round(); w.terrain.splat_b.get(c.y as usize * n + c.x as usize).map_or(0.0, |s| s[1] as f32 / 25.5) + hf.normal(p.x, p.y).y * 20.0 + if h(p) > 0.6 { 0.0 } else { -50.0 } }; f(*a).total_cmp(&f(*b)) }) {
        let d = ang(1, 7); let e = s.g(p - d * 3.4) + Vec3::Y * 2.0; s.shot("snow", cam(e, s.g(p) + vec3(d.x * 20.0, 1.0, d.y * 20.0), 0.95), &stand(p, d)); let e = s.g(p) + Vec3::Y * 9.0; s.shot("snow_wide", cam(e, s.g(p - d * 60.0), 0.95), &[]) } }
    if want("room") { use pal_core::glam::Vec3Swizzles; // stand among the furniture and look at the piece furthest away: always inside, never at a wall
        let c: Vec<Vec3> = w.objects.iter().filter(|o| s.reg.asset(o.mesh).name.starts_with("clutter/")).map(|o| o.pos).collect(); let mates = |p: Vec3| -> Vec<Vec3> { c.iter().copied().filter(|q| (q.y - p.y).abs() < 1.2 && q.xz().distance(p.xz()) < 4.0).collect() };
        let mut best: Vec<(usize, Vec3)> = c.iter().step_by(7).map(|p| (mates(*p).len(), *p)).collect(); best.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.x.total_cmp(&b.1.x))); let mut used: Vec<Vec3> = vec![];
        for (_, p) in best { if used.len() == 3 { break } if used.iter().any(|u| u.distance(p) < 120.0) { continue } let m = mates(p); let mid = m.iter().sum::<Vec3>() / m.len().max(1) as f32; let floor = m.iter().map(|q| q.y).fold(f32::MAX, f32::min); let Some(to) = m.iter().copied().max_by(|a, b| a.xz().distance(mid.xz()).total_cmp(&b.xz().distance(mid.xz()))) else { continue }; let back = (mid - to).with_y(0.0).normalize_or(Vec3::X);
            let e = vec3(mid.x, floor + 1.7, mid.z) + back * 0.8; s.shot(&format!("room{}", used.len()), cam(e, vec3(to.x, floor + 0.9, to.z), 1.2), &[]); println!("  exposure {:?}", s.r.exposure()); used.push(p) } }
    if want("squall") { let e = s.g(base) + Vec3::Y * 2.4; let c = cam(e, s.g(base + fwd * 60.0) + Vec3::Y * 26.0, 0.95); let mut sc = s.scene(c, &party, 0); sc.storm = Some(StormViz { center: base - fwd * 200.0, radius: 262.0, active: true }); let im = s.r.capture(&sc, 1600, 1040); im.save_png("shots/pal_render/isl_squall.png").map_err(|e| e.to_string())? }
    if want("far") { let q = base + fwd * 60.0; let e = s.g(base) + Vec3::Y * 11.0; s.shot("far", cam(e, s.g(q) + Vec3::Y * 1.0, 0.45), &[(q, yaw + 0.4, 0.0), (q - side * 4.0, yaw + 2.6, 0.0), (q + side * 5.0, yaw + 1.3, 5.2)]) }
    if args.iter().any(|a| a == "bench") { bench(&mut s, base, fwd, side, &party, true) } if args.iter().any(|a| a == "repeat") { bench(&mut s, base, fwd, side, &party, false) }
    if args.iter().any(|a| a == "scales") { let e = s.g(base) + Vec3::Y * 2.1; let to = s.g(base + fwd * 12.0) + Vec3::Y * 1.6; let keep = s.r.settings().scale; for k in [0.48f32, 0.67, 1.0] { s.r.settings().scale = k; let sc = s.scene(cam(e, to, 0.95), &party, 0); let im = s.r.capture(&sc, 2560, 1664); im.save_png(format!("shots/pal_render/scale_{:.0}.png", k * 100.0)).map_err(|e| e.to_string())? } s.r.settings().scale = keep }
    if args.iter().any(|a| a == "upscalers") { upscalers(&mut s, base, fwd, side, &party) } if args.iter().any(|a| a == "ours") { s.r.use_metalfx(false); println!("built-in upscaler:"); bench(&mut s, base, fwd, side, &party, false); s.r.use_metalfx(true) }
    println!("look check: {} target(s) missed", s.bad); if s.bad > 0 && args.iter().any(|a| a == "check") { return Err("look targets missed (docs/ADVISOR.md, gap 2)".into()) }
    Ok(())
}
}
