//! Numeric guarantees: finite, rigid, inside joint limits, continuous, planted, frame-rate independent.
use super::anim_math::*;
use super::*;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn g() -> AnimInput { AnimInput { grounded: true, ..Default::default() } }
fn run(a: &mut Animator, i: &AnimInput, n: usize) { for _ in 0..n { a.update(i, DT, 0, &flat) } }
fn rot(m: &Mat4) -> Quat { Quat::from_mat4(m).normalize() }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
fn local(a: &Animator, j: J) -> Quat { let p = JOINTS[j as usize].1; rot(&a.joints[p as usize]).conjugate() * rot(&a.joints[j as usize]) }
fn angle(q: Quat) -> f32 { 2.0 * q.w.abs().min(1.0).acos() }
/// Interior bend of a two-bone limb (0 = straight) and which side the middle joint is on, relative to the parent frame.
fn bend(a: &Animator, r: J, m: J, e: J) -> f32 { let (p, q, s) = (pos(&a.joints[r as usize]), pos(&a.joints[m as usize]), pos(&a.joints[e as usize])); (q - p).angle_between(s - q) }

/// Sim-like random driver: held inputs with random switches, consistent jumps, flicks, actions with plausible durations.
struct Fuzz { r: Rng, i: AnimInput, dur: f32, vy: f32, want: Vec3, turn: f32 }
impl Fuzz {
    fn new(seed: u64) -> Fuzz { Fuzz { r: Rng::new(seed), i: g(), dur: 0.0, vy: 0.0, want: Vec3::ZERO, turn: 0.0 } }
    fn step(&mut self, dt: f32) -> AnimInput {
        let r = &mut self.r; let i = &mut self.i; i.land_impact = 0.0;
        if r.chance(1.5 * dt) { let s = *r.pick(&[0.0, 0.0, 3.0, 4.2, 5.6, 7.8]); let a = r.range(-std::f32::consts::PI, std::f32::consts::PI); self.want = if s > 7.0 { vec3(0.0, 0.0, s) } else { vec3(a.sin() * s, 0.0, a.cos() * s) }; i.sprint = s > 7.0; }
        if r.chance(0.7 * dt) { i.crouch = !i.crouch } if r.chance(0.8 * dt) { self.turn = *r.pick(&[0.0, 0.0, 0.0, 2.0, -3.0, 9.0, -12.0]) } if r.chance(1.0 * dt) { i.ads = if i.ads > 0.0 { 0.0 } else { 0.01 } } i.ads = if i.ads > 0.0 { (i.ads + dt / 0.12).min(1.0) } else { 0.0 };
        i.yaw += self.turn * dt; i.yaw_rate = self.turn; i.aim_pitch = (i.aim_pitch + r.range(-4.0, 4.0) * dt * if r.chance(0.3) { 3.0 } else { 0.3 }).clamp(-1.5, 1.5);
        let d = vec2(self.want.x - i.vel_local.x, self.want.z - i.vel_local.z); let m = d.clamp_length_max(60.0 * dt); i.vel_local.x += m.x; i.vel_local.z += m.y;
        match i.mode {
            MoveMode::Ground => { if i.grounded { if r.chance(0.5 * dt) { i.grounded = false; self.vy = 8.0; i.time_in_air = 0.0 } } else { self.vy -= 24.0 * dt; i.time_in_air += dt; if self.vy < -8.0 && r.chance(0.5) { i.grounded = true; i.land_impact = -self.vy; self.vy = 0.0; i.time_in_air = 0.0 } } if r.chance(0.12 * dt) { i.mode = *r.pick(&[MoveMode::Skydive, MoveMode::Glide, MoveMode::Dead, MoveMode::Transport]); i.grounded = false } }
            m => { self.vy = match m { MoveMode::Skydive => -28.0 - 22.0 * r.f(), MoveMode::Glide => -7.0, _ => 0.0 }; if r.chance(0.8 * dt) { i.mode = if m == MoveMode::Skydive { MoveMode::Glide } else { MoveMode::Ground }; i.grounded = i.mode == MoveMode::Ground; self.vy = 0.0 } }
        }
        i.vel_local.y = if i.grounded { 0.0 } else { self.vy };
        if i.action != ActionKind::None { i.action_t += dt / self.dur; if i.action_t >= 1.0 || r.chance(0.6 * dt) { i.action = ActionKind::None; i.action_t = 0.0 } }
        else if i.mode == MoveMode::Ground { if r.chance(0.6 * dt) { use Hold::*; i.hold = *r.pick(&[Empty, Pickaxe, Rifle, Shotgun, Smg, Pistol, Sniper, Launcher, Throwable, Consumable, BuildPlan]); i.action = ActionKind::Swap; self.dur = 0.35; i.action_t = 0.0; i.action_seq += 1 } else if r.chance(2.0 * dt) { use ActionKind::*; let (a, d) = *r.pick(&[(Fire, 0.1), (PumpCycle, 0.6), (BoltCycle, 0.9), (Reload, 2.0), (ReloadShell, 0.5), (Swing, 0.5), (Throw, 0.45), (Consume, 2.0), (PlacePiece, 0.15), (EditPiece, 1.0), (Open, 0.8), (Celebrate, 3.0)]); i.action = a; self.dur = d; i.action_t = 0.0; i.action_seq += 1 } }
        *i
    }
}
fn slope(x: f32, z: f32) -> f32 { (x * 0.3 - z * 0.45).clamp(-0.6, 0.6) }

#[test] fn fuzz_finite_rigid_limits_continuous() {
    use J::*; let (mut worst, mut worst_hip) = ((0.0f32, 0usize, 0u64, 0usize, g()), 0.0f32); let mut lim = [0.0f32; 8]; let mut who = [(0u64, 0usize, g()); 8]; let mut raw = [0.0f32; 8]; let mut rwho = [(0u64, 0usize, g()); 8];
    for seed in 0..24u64 { for detail in [0u8, 2] { let mut f = Fuzz::new(seed * 31 + detail as u64); let mut a = Animator::new(); let mut prev: Option<(Vec<Quat>, Vec3)> = None;
        for n in 0..3600 { let i = f.step(DT); a.update(&i, DT, detail, &slope);
            for m in a.palette.iter().chain(&a.joints) { assert!(m.is_finite(), "seed {seed} frame {n} {i:?}") }
            for j in 2..JN { if j == Weapon as usize { continue } let p = JOINTS[j].1 as usize; let l0 = (JOINTS[j].2 - JOINTS[p].2).length(); let l = pos(&a.joints[j]).distance(pos(&a.joints[p])); assert!((l - l0).abs() < 1e-3, "bone {} stretched {l0} -> {l}", JOINTS[j].0); }
            let lq: Vec<Quat> = (0..JN).map(|j| if j == 0 { Quat::IDENTITY } else { rot(&a.joints[JOINTS[j].1 as usize]).conjugate() * rot(&a.joints[j]) }).collect(); let hp = pos(&a.joints[1]);
            if let Some((q, h)) = &prev { for j in 1..Weapon as usize { let d = angle(q[j].conjugate() * lq[j]); if d > worst.0 { worst = (d, j, seed, n, i) } } worst_hip = worst_hip.max(h.distance(hp)); }
            for (k, v) in [angle(local(&a, Spine)), angle(local(&a, Chest)), angle(local(&a, Neck)), angle(local(&a, Head)), bend(&a, UpArmL, ForeArmL, HandL).max(bend(&a, UpArmR, ForeArmR, HandR)), bend(&a, ThighL, ShinL, FootL).max(bend(&a, ThighR, ShinR, FootR)), angle(local(&a, HandL)).max(angle(local(&a, HandR))), angle(local(&a, FootL)).max(angle(local(&a, FootR)))].into_iter().enumerate() { if v > raw[k] && !a.ofs.iter().any(|o| o.live()) { raw[k] = v; rwho[k] = (seed, n, i) } if v > lim[k] { lim[k] = v; who[k] = (seed, n, i) } }
            prev = Some((lq, hp)); } } }
    println!("max joint step {:.3} rad ({} seed {} frame {}) hips {:.3} m\n  {:?}\nmax angles spine {:.2} chest {:.2} neck {:.2} head {:.2} elbow {:.2} knee {:.2} wrist {:.2} ankle {:.2}", worst.0, JOINTS[worst.1].0, worst.2, worst.3, worst_hip, worst.4, lim[0], lim[1], lim[2], lim[3], lim[4], lim[5], lim[6], lim[7]);
    println!("max authored (no blend active) {raw:.2?}"); for k in 4..8 { println!("limit raw {k}: {:?}", rwho[k]) }
    for k in 0..8 { if lim[k] > [0.85, 0.85, 1.1, 1.2, 2.75, 2.75, 1.9, 1.7][k] { println!("limit {k}: {:?}", who[k]) } }
    assert!(worst.0 < 0.8, "joint pop {worst:?}"); assert!(worst_hip < 0.16, "hip pop {worst_hip}");
    assert!(lim[0] < 0.85 && lim[1] < 0.85 && lim[2] < 1.1 && lim[3] < 1.2, "spine limits {lim:?}"); assert!(lim[4] < 2.75 && lim[5] < 2.75, "hinge limits {lim:?}"); assert!(lim[6] < 2.4 && lim[7] < 2.0, "wrist/ankle limits {lim:?}");
}
/// The knee must bend forward and the elbow must never invert: hinge rotation stays on the anatomical side in every steady gait.
#[test] fn hinges_do_not_flip() {
    use J::*; for (x, z) in [(0.0, 5.6), (0.0, 7.8), (5.6, 0.0), (-5.6, 0.0), (0.0, -5.0), (4.0, 4.0), (-3.6, -3.6), (0.0, 1.5), (0.0, 0.0)] { for crouch in [false, true] { if crouch && z > 4.5 { continue } for hold in [Hold::Empty, Hold::Rifle, Hold::Pistol, Hold::Pickaxe] {
        let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(x, 0.0, z), crouch, hold, sprint: z > 7.0, ..g() }; run(&mut a, &i, 60);
        for _ in 0..90 { a.update(&i, DT, 0, &flat); for (t, s, f) in [(ThighL, ShinL, FootL), (ThighR, ShinR, FootR)] { let (p, q, r) = (pos(&a.joints[t as usize]), pos(&a.joints[s as usize]), pos(&a.joints[f as usize])); let fwd = rot(&a.joints[Hips as usize]) * -Vec3::Z; let mid = p + (r - p) * ((q - p).dot(r - p) / (r - p).length_squared()); let off = q - mid; if off.length() > 0.03 { assert!(off.normalize().dot(fwd) > 0.15, "knee inverted at v=({x},{z}) crouch={crouch}: {off}") } }
            for (u, l, h, k) in [(UpArmL, ForeArmL, HandL, -1.0), (UpArmR, ForeArmR, HandR, 1.0)] { let (p, q, r) = (pos(&a.joints[u as usize]), pos(&a.joints[l as usize]), pos(&a.joints[h as usize])); let c = rot(&a.joints[Chest as usize]); let mid = p + (r - p) * ((q - p).dot(r - p) / (r - p).length_squared()); let off = c.conjugate() * (q - mid); if off.length() > 0.03 { let o = off.normalize(); assert!(o.y < 0.3 || o.z > 0.0 || o.x * k > 0.3, "elbow inverted {hold:?}: {o}") } } } } } }
}
/// World-space drift of the ball of every planted foot while it is loaded.
fn slide(x: f32, z: f32, crouch: bool, hz: f32) -> (f32, f32) {
    let dt = 1.0 / hz; let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(x, 0.0, z), crouch, sprint: z > 7.0, ..g() }; for _ in 0..(hz * 1.5) as usize { a.update(&i, dt, 0, &flat) }
    let v = vec3(x, 0.0, -z); let mut last: [Option<Vec3>; 2] = [None; 2]; let (mut sum, mut max, mut n) = (0.0f32, 0.0f32, 0); let mut w = Vec3::ZERO;
    for _ in 0..(hz * 3.0) as usize { a.update(&i, dt, 0, &flat); w += v * dt; let pl = a.feet_planted(); for s in 0..2 { let toe = w + pos(&a.joints[[J::ToeL, J::ToeR][s] as usize]); if pl[s] { if let Some(l) = last[s] { let d = vec2(toe.x - l.x, toe.z - l.z).length() / dt; sum += d; max = max.max(d); n += 1 } last[s] = Some(toe) } else { last[s] = None } } }
    (sum / n.max(1) as f32, max)
}
#[test] fn feet_do_not_slide() {
    for (name, x, z, c) in [("walk", 0.0, 1.5, false), ("ads", 0.0, 4.2, false), ("run", 0.0, 5.6, false), ("sprint", 0.0, 7.8, false), ("strafe", 5.6, 0.0, false), ("strafe_l", -5.6, 0.0, false), ("back", 0.0, -5.0, false), ("diag", 3.96, 3.96, false), ("crouch", 0.0, 3.0, true)] { let (avg, max) = slide(x, z, c, 60.0); println!("slide {name:9} mean {:.1} mm/s  max {:.1} mm/s", avg * 1000.0, max * 1000.0); assert!(avg < 0.05 && max < 0.6, "{name} slides: {avg} {max}") }
}
#[test] fn hands_stay_on_the_weapon() {
    for hold in [Hold::Rifle, Hold::Shotgun, Hold::Smg, Hold::Pistol, Hold::Sniper, Hold::Launcher] { for pitch in [-1.3f32, -0.6, 0.0, 0.6, 1.3] { for ads in [0.0, 1.0] { for (x, z) in [(0.0, 0.0), (0.0, 5.6), (5.0, 0.0), (0.0, -5.0)] {
        let mut a = Animator::new(); let i = AnimInput { hold, aim_pitch: pitch, ads, vel_local: vec3(x, 0.0, z), ..g() }; run(&mut a, &i, 90); let w = a.weapon_xform(); let d = def(hold); let b = binds(); let mut worst = 0.0f32;
        for _ in 0..40 { a.update(&i, DT, 0, &flat); let h = a.joints[J::HandL as usize]; let palm = pos(&h) + rot(&h) * (b.h0[L] * 0.072 + b.p0[L] * 0.02); let l = a.weapon_xform().inverse().transform_point3(palm); worst = worst.max(vec2(l.x - d.left[0], l.y - d.left[1]).length()); }
        assert!(worst < 0.025, "{hold:?} pitch {pitch} ads {ads} v {x},{z}: left hand {worst} m off the fore-end axis");
        if ads > 0.5 { let f = w.transform_vector3(-Vec3::Z); assert!(f.angle_between(look_dir(0.0, pitch)) < 0.02, "{hold:?} barrel off aim {f}"); let eye = pos(&a.joints[J::Head as usize]) + rot(&a.joints[J::Head as usize]) * vec3(0.03, 0.095, -0.085); let e = a.weapon_xform().inverse().transform_point3(eye); assert!((e.y - d.sight).abs() < 0.03, "{hold:?} pitch {pitch}: sight {} vs eye {}", d.sight, e.y) }
    } } } }
}
#[test] fn frame_rate_independent() {
    let sim = |hz: f32| { let mut a = Animator::new(); for n in 0..(hz * 1.6) as usize { let t = n as f32 / hz; let v = 5.6 * saturate(t / 0.1); a.update(&AnimInput { vel_local: vec3(0.0, 0.0, v), hold: Hold::Rifle, crouch: t > 0.8, ..g() }, 1.0 / hz, 0, &flat) } (0..JN).map(|j| pos(&a.joints[j])).collect::<Vec<_>>() };
    let (a, b, c) = (sim(120.0), sim(60.0), sim(30.0)); let d = |a: &[Vec3], b: &[Vec3]| [J::Hips, J::Head, J::HandL, J::HandR].iter().map(|j| a[*j as usize].distance(b[*j as usize])).fold(0.0, f32::max); println!("fps drift 120/60 {:.3} m, 120/30 {:.3} m", d(&a, &b), d(&a, &c)); assert!(d(&a, &b) < 0.04 && d(&a, &c) < 0.10);
}
#[test] fn motion_vectors_and_edge_cases() {
    let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(0.0, 0.0, 5.6), ..g() }; a.update(&i, DT, 0, &flat); assert_eq!(a.palette, a.prev_palette, "first frame must have no motion"); let p = a.palette.clone(); a.update(&i, DT, 0, &flat); assert_eq!(p, a.prev_palette); a.freeze(); assert_eq!(a.palette, a.prev_palette); let p = a.palette.clone(); a.update(&i, 0.0, 0, &flat); assert_eq!(p, a.palette);
    let bad = AnimInput { vel_local: vec3(f32::NAN, f32::INFINITY, 1e9), yaw: f32::NAN, aim_pitch: f32::NAN, action_t: f32::NAN, ads: 7.0, slope: f32::NAN, ..g() }; for _ in 0..30 { a.update(&bad, f32::NAN, 0, &|_, _| f32::NAN); a.update(&bad, 5.0, 1, &flat) } run(&mut a, &g(), 60); assert!(a.palette.iter().all(|m| m.is_finite()));
}

/// A `const NAME: f32 = x;` straight from the simulation's source: there is no dependency between the crates to import it through.
fn sim_number(key: &str) -> f32 {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../pal_sim/src/combat.rs"); let s = std::fs::read_to_string(p).expect("pal_sim/src/combat.rs"); let at = s.find(key).unwrap_or_else(|| panic!("`{key}` is gone from pal_sim combat.rs: contact timing moved, retime anim_upper.rs")) + key.len();
    s[at..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().parse().unwrap()
}
/// Contact and release must be where the simulation resolves them, and the pose must actually be there: the pick head at full reach, the hand at its fastest.
#[test] fn contact_times_match_the_simulation() {
    let (swing, hit) = (sim_number("const SWING: f32 ="), sim_number("const SWING_HIT: f32 =")); let (throw, release) = (sim_number("const THROW: f32 ="), sim_number("const THROW_RELEASE: f32 =")); println!("sim: swing {hit}/{swing}, throw {release}/{throw}");
    assert!((SWING_HIT_T - hit / swing).abs() < 1e-3, "swing contact {SWING_HIT_T} vs sim {}", hit / swing); assert!((THROW_RELEASE_T - release / throw).abs() < 1e-3, "throw release {THROW_RELEASE_T} vs sim {}", release / throw);
    // where the business end is at each 240 Hz step
    let trace = |hold: Hold, act: ActionKind, dur: f32, tip: Vec3| -> Vec<Vec3> { let mut a = Animator::new(); let dt = 1.0 / 240.0; for _ in 0..240 { a.update(&AnimInput { hold, ..g() }, dt, 0, &flat) } (1..(dur / dt) as usize).map(|n| { a.update(&AnimInput { hold, action: act, action_t: n as f32 * dt / dur, action_seq: 1, ..g() }, dt, 0, &flat); a.weapon_xform().transform_point3(tip) }).collect() };
    let p = trace(Hold::Pickaxe, ActionKind::Swing, swing, vec3(0.0, 0.5, 0.0)); let at = (hit * 240.0) as usize - 1; let v = |p: &[Vec3], n: usize| p[n].distance(p[n - 1]) * 240.0; let peak = (1..p.len()).max_by(|a, b| v(&p, *a).total_cmp(&v(&p, *b))).unwrap(); println!("pick head at contact {:?}, peak speed {:.1} m/s at {:.3} s", p[at], v(&p, peak), (peak + 1) as f32 / 240.0);
    assert!(p[at].z < -0.75, "the pick is not out in front at contact: {}", p[at]); let lead = (at as f32 - peak as f32) / 240.0; assert!((-0.005..0.05).contains(&lead), "strike peaks {lead} s before contact");
    let p = trace(Hold::Throwable, ActionKind::Throw, throw, Vec3::ZERO); let at = (release * 240.0) as usize - 1; let fwd = |n: usize| (p[n - 1].z - p[n].z) * 240.0; let peak = (1..p.len()).max_by(|a, b| fwd(*a).total_cmp(&fwd(*b))).unwrap(); println!("hand at release {:?}, peak {:.1} m/s at {:.3} s", p[at], fwd(peak), (peak + 1) as f32 / 240.0);
    assert!((at as f32 - peak as f32).abs() / 240.0 < 0.035, "hand is fastest at {} s", peak as f32 / 240.0); assert!(p[at].z < -0.3 && p[at].y > 1.4, "release point {}", p[at]);
}
/// Hit-stop: the pick stays put for 2-3 frames, legs carry on, and the swing still ends on time.
#[test] fn hit_stop_holds_and_catches_up() {
    let run = |hz: f32, stop: Option<bool>| { let dt = 1.0 / hz; let mut a = Animator::new(); for _ in 0..hz as usize { a.update(&AnimInput { hold: Hold::Pickaxe, ..g() }, dt, 0, &flat) } let mut fired = false; let mut out = vec![]; for n in 1..(hz * 0.8) as usize { let t = n as f32 * dt; let i = if t < 0.5 { AnimInput { hold: Hold::Pickaxe, action: ActionKind::Swing, action_t: t / 0.5, action_seq: 1, ..g() } } else { AnimInput { hold: Hold::Pickaxe, action_seq: 1, ..g() } }; if !fired && t >= 0.15 - 1e-4 { fired = true; if let Some(c) = stop { a.contact(c) } } a.update(&i, dt, 0, &flat); out.push((t, a.upper.t, a.weapon_xform().transform_point3(vec3(0.0, 0.5, 0.0)))) } out };
    for (crit, want) in [(false, HIT_STOP[0]), (true, HIT_STOP[1])] { for hz in [60.0f32, 120.0] { let o = run(hz, Some(crit)); let held = o.iter().filter(|x| x.0 > 0.151 && x.0 < 0.49 && x.1 <= SWING_HIT_T + 0.012).count() as f32 / hz; println!("hit-stop crit {crit} at {hz} Hz: held {:.0} ms of {:.0}", held * 1000.0, want * 1000.0); assert!((held - want).abs() <= 1.0 / hz + 1e-3, "held {held}"); let free = run(hz, None); let e = o.last().unwrap().2.distance(free.last().unwrap().2); assert!(e < 0.02, "swing ends {e} m away from the free one"); } }
}
fn lean_of(a: &Animator) -> f32 { let d = pos(&a.joints[J::Neck as usize]) - pos(&a.joints[J::Hips as usize]); let r = bp(J::Neck) - bp(J::Hips); ((-d.z).atan2(d.y) - (-r.z).atan2(r.y)).to_degrees() }
/// Body language of the run: torso lean, counter-rotation, bounce, and a head that does not nod or swing.
#[test] fn run_posture() {
    for (name, z, hold, lo, hi) in [("run", 5.6, Hold::Empty, 8.0, 12.0), ("run rifle", 5.6, Hold::Rifle, 8.0, 12.0), ("sprint", 7.8, Hold::Empty, 15.0, 18.0), ("sprint rifle", 7.8, Hold::Rifle, 15.0, 18.0)] {
        let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(0.0, 0.0, z), sprint: z > 7.0, hold, ..g() }; run(&mut a, &i, 120); let (mut l, mut hy, mut hips, mut cy, mut head, mut hx) = (0.0, vec![], vec![], vec![], vec![], vec![]); let n = 240; let yaw = |q: Quat| { let f = q * -Vec3::Z; (-f.x).atan2(-f.z).to_degrees() };
        for _ in 0..n { a.update(&i, DT, 0, &flat); l += lean_of(&a) / n as f32; hy.push(pos(&a.joints[J::Hips as usize]).y); hips.push(yaw(rot(&a.joints[J::Hips as usize]))); cy.push(yaw(rot(&a.joints[J::Chest as usize]))); let f = rot(&a.joints[J::Head as usize]) * -Vec3::Z; head.push(f.y.asin().to_degrees()); hx.push(yaw(rot(&a.joints[J::Head as usize]))); }
        let r = |v: &[f32]| v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min); println!("{name:13} lean {l:.1} deg  hip yaw {:.0}  chest yaw {:.0}  bounce {:.1} cm  head nod {:.1} swing {:.1} deg  step {:.2} m, {:.2}/s", r(&hips), r(&cy), r(&hy) * 100.0, r(&head), r(&hx), cycle_length(z, false) * 0.5, z / (cycle_length(z, false) * 0.5));
        assert!((lo..=hi).contains(&l), "{name}: lean {l}"); assert!(r(&head) < 2.5 && r(&hx) < 2.5, "{name}: head moves {} {}", r(&head), r(&hx));
    }
}
/// Every start, stop, reversal and turn: no joint may jump. Reported as the largest per-frame rotation and hip step, with the frame it happened on.
#[test] fn transitions_do_not_pop() {
    let r = |t: f32, d: f32| saturate(t / d); type F = Box<dyn Fn(f32) -> AnimInput>; let m = |x: f32, z: f32| AnimInput { vel_local: vec3(x, 0.0, z), ..g() };
    let clips: Vec<(&str, F)> = vec![("start", Box::new(move |t| m(0.0, 5.6 * r(t, 0.1)))), ("stop", Box::new(move |t| m(0.0, 5.6 * (1.0 - r(t, 0.08))))), ("sprint_start", Box::new(move |t| AnimInput { sprint: t > 0.0, ..m(0.0, 7.8 * r(t, 0.14)) })), ("sprint_stop", Box::new(move |t| AnimInput { sprint: t < 0.0, ..m(0.0, 7.8 * (1.0 - r(t, 0.1))) })), ("reverse", Box::new(move |t| m(0.0, 5.6 - 11.2 * r(t, 0.16)))), ("strafe_flip", Box::new(move |t| m(-5.6 + 11.2 * r(t, 0.16), 0.0))), ("turn", Box::new(|t| AnimInput { yaw: 2.6 * saturate(t), yaw_rate: if t > 0.0 && t < 1.0 { 2.6 } else { 0.0 }, ..g() })), ("flick", Box::new(|t| AnimInput { yaw: 12.0 * t.clamp(0.0, 0.15), yaw_rate: if t > 0.0 && t < 0.15 { 12.0 } else { 0.0 }, ..g() })), ("run_sprint", Box::new(move |t| AnimInput { sprint: t > 0.0, ..m(0.0, 5.6 + 2.2 * r(t, 0.08)) }))];
    let mut bad: Vec<String> = vec![]; for hold in [Hold::Empty, Hold::Rifle, Hold::Pickaxe] { for (name, f) in &clips { let mut worst = (0.0f32, 0usize, 0.0f32); let mut hip = (Vec3::ZERO, 0.0f32, 0usize, 0.0f32, 0.0f32); let mut jerk = (0.0f32, 0usize, 0.0f32);
        for k in 0..8 { let mut a = Animator::new(); let t0 = -1.0 - k as f32 * 0.067; let mut prev: Option<Vec<Quat>> = None; let mut om: Vec<Vec3> = vec![Vec3::ZERO; JN]; let mut hp: Option<Vec3> = None; let n = ((1.2 - t0) / DT) as usize; for s in 0..n { let t = t0 + s as f32 * DT; a.update(&AnimInput { hold, ..f(t) }, DT, 0, &flat); let q: Vec<Quat> = (0..JN).map(|j| rot(&a.joints[j])).collect(); let h = pos(&a.joints[1]);
            if let (Some(p), Some(h0)) = (&prev, hp) { for j in 1..J::Back1 as usize { if matches!(j, 10 | 11 | 12 | 17 | 18 | 19) { continue } let d = q[j] * p[j].conjugate(); let d = if d.w < 0.0 { -d } else { d }; let w = d.to_scaled_axis(); if t > -0.02 { if w.length() > worst.0 { worst = (w.length(), j, t) } let e = (w - om[j]).length(); if e > jerk.0 { jerk = (e, j, t) } } om[j] = w; } if t > -0.02 && h.distance(h0) > hip.0.length() { hip = (h - h0, t, k, a.reach, a.gnd) } } prev = Some(q); hp = Some(h); } }
        println!("{hold:?} {name:12} max turn {:.2} rad/frame ({} at {:.2} s)  change {:.2} ({} at {:.2} s)  hips {:.0} mm/frame {:.3} at {:.2} s run {} reach {:.2}", worst.0, JOINTS[worst.1].0, worst.2, jerk.0, JOINTS[jerk.1].0, jerk.2, hip.0.length() * 1000.0, hip.0, hip.1, hip.2, hip.3); if worst.0 > 0.72 || hip.0.length() > 0.055 { bad.push(format!("{hold:?} {name}")) } } }
    assert!(bad.is_empty(), "pops: {bad:?}");
}
/// Bodies end lying on the ground they fell on: nothing floats, nothing is buried, whatever the slope and the direction.
#[test] fn the_fallen_lie_on_the_ground() {
    let mut kinds = std::collections::BTreeSet::new(); let slopes: [(&str, fn(f32, f32) -> f32); 5] = [("flat", |_, _| 0.0), ("up", |_, z| -z * 0.4), ("down", |_, z| z * 0.4), ("side", |x, _| x * 0.45), ("diag", |x, z| x * 0.25 + z * 0.3)];
    for (sn, gr) in slopes { for (dir, speed) in [(Some(vec3(0.0, 0.0, 1.0)), 0.0), (Some(vec3(0.0, 0.0, -1.0)), 0.0), (Some(vec3(1.0, 0.0, 0.1)), 0.0), (Some(vec3(-1.0, 0.0, -0.1)), 0.0), (Some(vec3(0.7, 0.0, 0.7)), 0.0), (Some(vec3(-0.6, 0.0, -0.8)), 0.0), (None, 0.0), (None, 5.6), (Some(vec3(0.0, 0.0, -1.0)), 5.6)] { for detail in [0u8, 2] {
        let mut a = Animator::new(); for _ in 0..60 { a.update(&AnimInput { vel_local: vec3(0.0, 0.0, speed), hold: Hold::Rifle, ..g() }, DT, detail, &gr) } if let Some(d) = dir { a.set_hit(d) } for n in 0..100 { a.update(&AnimInput { mode: MoveMode::Dead, vel_local: vec3(0.0, 0.0, if n == 0 { speed } else { 0.0 }), ..g() }, DT, detail, &gr) }
        kinds.insert(format!("{:?}", a.modes.fall.kind)); let ht = |j: J| { let p = pos(&a.joints[j as usize]); p.y - gr(p.x, p.z) }; use J::*; let all: Vec<(J, f32)> = [Hips, Chest, Head, HandL, HandR, FootL, FootR, ShinL, ShinR, ForeArmL, ForeArmR].into_iter().map(|j| (j, ht(j))).collect(); let lo = all.iter().cloned().fold((Hips, 9.0f32), |a, b| if b.1 < a.1 { b } else { a }); let core = ht(Hips).max(ht(Chest));
        assert!(lo.1 > -0.03, "{sn} {dir:?} v{speed} {:?}: {:?} is {:.2} m under the ground", a.modes.fall.kind, lo.0, -lo.1); assert!(core < 0.36 && ht(Head) < 0.42, "{sn} {dir:?} {:?}: floating {core} head {}", a.modes.fall.kind, ht(Head)); } } }
    println!("falls seen: {kinds:?}"); assert!(kinds.len() >= 5, "{kinds:?}");
}
/// Standing about must stay alive without drifting, and be identical on a replay.
#[test] fn idle_life() {
    for hold in [Hold::Empty, Hold::Pickaxe, Hold::Rifle, Hold::Shotgun, Hold::Smg, Hold::Pistol, Hold::Sniper, Hold::Launcher, Hold::Throwable, Hold::Consumable, Hold::BuildPlan] { let play = || { let mut a = Animator::new(); let mut n = 0; let mut max = 0.0f32; let mut last = 0; for _ in 0..60 * 60 { a.update(&AnimInput { hold, ..g() }, DT, 0, &flat); if a.upper.count() != last { last = a.upper.count(); n += 1 } let h = rot(&a.joints[J::Head as usize]); max = max.max(angle(h)); } (n, max, a.palette.clone()) }; let (a, b) = (play(), play()); assert_eq!(a.2, b.2, "{hold:?} differs on replay"); println!("{hold:?}: {} fidgets a minute, head turns up to {:.2} rad", a.0, a.1); assert!((3..=12).contains(&a.0) && a.1 > 0.2 && a.1 < 1.0, "{hold:?} {} {}", a.0, a.1); }
}
/// After any change of direction the legs must run the new way: feet land ahead of the hips along the direction of travel within half a second.
#[test] fn reversals_turn_the_stride_around() {
    for (n, a0, b0) in [("forward to back", vec2(0.0, 5.6), vec2(0.0, -5.0)), ("back to forward", vec2(0.0, -5.0), vec2(0.0, 5.6)), ("left to right", vec2(-5.6, 0.0), vec2(5.6, 0.0)), ("diagonal", vec2(4.0, 4.0), vec2(-4.0, -4.0)), ("quarter", vec2(0.0, 5.6), vec2(5.6, 0.0))] { for k in 0..6 {
        let mut a = Animator::new(); let i = |v: Vec2| AnimInput { vel_local: vec3(v.x, 0.0, v.y), hold: Hold::Rifle, ..g() }; run(&mut a, &i(a0), 90 + k * 5); for s in 0..10 { a.update(&i(a0.lerp(b0, s as f32 / 9.0)), DT, 0, &flat) } run(&mut a, &i(b0), 20);
        let d = vec2(b0.x, -b0.y).normalize(); assert!(a.gait.dir.dot(d) > 0.98, "{n}: stride still points {}", a.gait.dir); let mut hits = vec![]; for _ in 0..60 { a.update(&i(b0), DT, 0, &flat); let st = a.foot_strikes(); for s in 0..2 { if st[s] { hits.push(a.gait.feet[s].ball.dot(d)) } } } assert!(hits.len() >= 4 && hits.iter().all(|h| *h > 0.12), "{n} run {k}: feet land at {hits:.2?} along the way"); } }
}
/// A hit must be seen: the chest gives way along the shot at once, and is back within a quarter of a second.
#[test] fn flinch_reads_and_recovers() {
    for hold in [Hold::Empty, Hold::Rifle] { for (d, ax) in [(vec3(0.0, 0.0, -1.0), Vec3::Z), (vec3(1.0, 0.0, 0.0), Vec3::X), (vec3(-1.0, 0.0, 0.0), -Vec3::X)] {
        let i = AnimInput { hold, ..g() }; let mut a = Animator::new(); let mut b = Animator::new(); run(&mut a, &i, 60); run(&mut b, &i, 60); a.flinch(d, 1.0); let mut c = vec![]; for _ in 0..24 { a.update(&i, DT, 0, &flat); b.update(&i, DT, 0, &flat); let up = |a: &Animator| rot(&a.joints[J::Chest as usize]) * Vec3::Y; c.push((up(&a) - up(&b)).dot(ax)) }
        let (k, m) = c.iter().cloned().enumerate().fold((0, 0.0f32), |p, x| if x.1 > p.1 { x } else { p }); println!("flinch {hold:?} {ax}: {:.1} deg at {:.0} ms, {:.1} deg after 250 ms", m.asin().to_degrees(), (k + 1) as f32 * DT * 1000.0, c[14].asin().to_degrees());
        assert!(m > 0.12 && m < 0.40 && (k + 1) as f32 * DT < 0.09 && c[14].abs() < 0.05, "{hold:?} {ax}: peak {m} at frame {k}, left {}", c[14]); } }
}
fn wet(phase: f32, effort: f32) -> Swim { Swim { phase, effort, depth: 1.1, under: 4.0, afloat: true } }
/// Every way in, through and out of the water, at 12 points of the stroke: no joint and no hip may jump.
#[test] fn swimming_does_not_pop() {
    type F = Box<dyn Fn(f32) -> (AnimInput, Option<Swim>)>; let m = |x: f32, z: f32| AnimInput { vel_local: vec3(x, 0.0, z), ..g() }; let u = |t: f32, d: f32| saturate(t / d); let dry = |d: f32| Some(Swim { depth: d, ..Default::default() });
    let clips: Vec<(&str, F)> = vec![
        ("wade in", Box::new(move |t| (m(0.0, lerp(5.6, 3.0, u(t + 0.8, 0.8))), if t < 0.0 { dry(1.1 * u(t + 0.8, 0.8)) } else { Some(wet(0.91 * t, 0.5)) }))), ("wade in, stop", Box::new(move |t| (m(0.0, 3.0 * (1.0 - u(t, 0.2))), if t < 0.0 { dry(1.1) } else { Some(wet(0.385 * t, 0.0)) }))),
        ("tread to swim", Box::new(move |t| (m(0.0, 3.0 * u(t, 0.25)), Some(wet(0.385 * t + 0.525 * t.max(0.0), 0.5 * u(t, 0.3)))))), ("swim to tread", Box::new(move |t| (m(0.0, 3.0 * (1.0 - u(t, 0.25))), Some(wet(0.91 * t, 0.5 * (1.0 - u(t, 0.3))))))),
        ("normal to fast", Box::new(move |t| (m(0.0, lerp(3.0, 4.53, u(t, 0.3))), Some(wet(0.91 * t + 0.42 * t.max(0.0), lerp(0.5, 1.0, u(t, 0.3))))))), ("fast to normal", Box::new(move |t| (m(0.0, lerp(4.53, 3.0, u(t, 0.3))), Some(wet(1.33 * t - 0.42 * t.max(0.0), lerp(1.0, 0.5, u(t, 0.3))))))),
        ("about turn", Box::new(move |t| (m(0.0, 3.0 - 6.0 * u(t, 0.4)), Some(wet(0.91 * t, 0.5))))), ("camera turn", Box::new(move |t| (AnimInput { yaw: 2.4 * u(t, 0.4), ..m(0.0, 4.53) }, Some(wet(1.33 * t, 1.0))))),
        ("wade out", Box::new(move |t| (m(0.0, 3.0), if t < 0.0 { Some(Swim { under: (-t * 1.2).max(0.0), ..wet(0.91 * t, 0.5) }) } else { dry(1.1 - 0.6 * t) }))), ("jump out", Box::new(move |t| if t < 0.0 { (m(0.0, 3.0), Some(wet(0.91 * t, 0.5))) } else { (AnimInput { grounded: false, time_in_air: t, vel_local: vec3(0.0, 8.0 - 24.0 * t, 3.0), ..g() }, None) })),
        ("jump out, still", Box::new(move |t| if t < 0.0 { (g(), Some(wet(0.385 * t, 0.0))) } else { (AnimInput { grounded: false, time_in_air: t, vel_local: vec3(0.0, 8.0 - 24.0 * t, 0.0), ..g() }, None) })), ("aim", Box::new(move |t| (AnimInput { ads: u(t, 0.12), ..m(0.0, 3.0 * (1.0 - u(t, 0.3))) }, Some(wet(0.91 * t, 0.5)))))];
    let mut bad: Vec<String> = vec![]; for hold in [Hold::Empty, Hold::Rifle] { for (name, f) in &clips { let mut worst = (0.0f32, 0usize, 0.0f32, 0); let mut hip = (0.0f32, 0.0f32, 0); for k in 0..12 { let mut a = Animator::new(); let t0 = -2.0; let mut prev: Option<Vec<Quat>> = None; let mut h0 = Vec3::ZERO; for s in 0..192 { let t = t0 + s as f32 * DT; if name.starts_with("jump") && t > 0.6 { break } let (i, w) = f(t); a.set_swim(w.map(|w| Swim { phase: w.phase + k as f32 / 12.0, ..w })); a.update(&AnimInput { hold, ..i }, DT, 0, &flat); let q: Vec<Quat> = (0..JN).map(|j| rot(&a.joints[j])).collect(); let h = pos(&a.joints[1]);
        if let Some(p) = &prev { if t > -0.9 { for j in 1..J::Back1 as usize { if matches!(j, 10 | 11 | 12 | 17 | 18 | 19) { continue } let w = q[j].angle_between(p[j]); if w > worst.0 { worst = (w, j, t, k) } } let d = h.distance(h0); if d > hip.0 { hip = (d, t, k) } } } prev = Some(q); h0 = h; } }
        println!("water {hold:?} {name:16} max turn {:.1} deg/frame ({} at {:.2} s, run {})  hips {:.0} mm/frame at {:.2} s", worst.0.to_degrees(), JOINTS[worst.1].0, worst.2, worst.3, hip.0 * 1000.0, hip.1); if worst.0 > 0.72 || hip.0 > 0.055 { bad.push(format!("{hold:?} {name}")) } } }
    assert!(bad.is_empty(), "pops: {bad:?}");
}
/// The stroke belongs to the simulation: hands arrive in front exactly at their phase, and somebody treading can breathe.
#[test] fn strokes_follow_the_phase() {
    for (effort, speed) in [(0.5, 3.26), (1.0, 4.53), (0.5, 2.35), (1.0, 3.27)] { let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(0.0, 0.0, speed), ..g() }; let mut far = [(0.0f32, 0.0f32); 2]; let mut air = 0.0f32; for s in 0..600 { let p = (s as f32 / 100.0).fract(); a.set_swim(Some(wet(p, effort))); a.update(&i, DT, 0, &flat); if s >= 500 { for (n, j) in [J::HandL, J::HandR].into_iter().enumerate() { let z = -pos(&a.joints[j as usize]).z; if z > far[n].0 { far[n] = (z, p) } } air = air.max(pos(&a.joints[J::Head as usize]).y - 1.1) } }
        println!("stroke {effort}: left hand furthest ahead at phase {:.2}, right at {:.2}, head up to {air:.2} m above the water", far[0].1, far[1].1); let near = |p: f32, w: f32| (p - w + 0.5).rem_euclid(1.0) - 0.5; assert!(near(far[0].1, 0.0).abs() < 0.10, "left at {}", far[0].1); assert!(near(far[1].1, if effort > 0.8 { 0.5 } else { 0.0 }).abs() < 0.10, "right at {}", far[1].1); assert!(air > 0.0); }
    let mut a = Animator::new(); for s in 0..900 { a.set_swim(Some(wet(s as f32 * DT / 2.6, 0.0))); a.update(&g(), DT, 0, &flat); if s > 120 { let h = pos(&a.joints[J::Neck as usize]).y - 1.1; assert!((-0.12..0.10).contains(&h), "neck {h} m from the surface") } }
}
/// Anything the network or a teleport can throw at it: finite, no jump past the limiter, nothing below the bottom.
#[test] fn water_fuzz() {
    for seed in 0..12u64 { let mut r = Rng::new(900 + seed); let mut a = Animator::new(); let mut i = g(); let mut w: Option<Swim> = None; let mut ph = 0.0; let mut prev: Option<Vec<Quat>> = None; let mut worst = 0.0f32; for _ in 0..3000 { if r.chance(0.03) { i.vel_local = vec3(r.range(-5.0, 5.0), 0.0, r.range(-5.0, 5.0)) * r.range(0.0, 1.0).round() } if r.chance(0.02) { i.ads = r.range(0.0, 1.0).round() } if r.chance(0.02) { i.hold = *r.pick(&[Hold::Empty, Hold::Rifle, Hold::Pickaxe, Hold::Pistol]) } if r.chance(0.02) { i.yaw += r.range(-1.0, 1.0) } if r.chance(0.02) { w = if r.chance(0.7) { Some(Swim { phase: 0.0, effort: r.range(0.0, 1.0), depth: r.range(0.9, 1.2), under: r.range(0.0, 2.0), afloat: r.chance(0.8) }) } else { None } } i.grounded = w.is_some() || !r.chance(0.01); ph += 0.017; let s = w.map(|w| Swim { phase: ph, ..w }); a.set_swim(s); a.update(&i, DT, r.range(0.0, 2.9) as u8, &flat);
        let q: Vec<Quat> = (0..JN).map(|j| rot(&a.joints[j])).collect(); for m in &a.joints { assert!(m.is_finite()) } if let Some(p) = &prev { for j in 1..J::Back1 as usize { if matches!(j, 10 | 11 | 12 | 17 | 18 | 19) { continue } worst = worst.max((JOINTS[j].1 > 0).then(|| (q[JOINTS[j].1 as usize].conjugate() * q[j]).angle_between(p[JOINTS[j].1 as usize].conjugate() * p[j])).unwrap_or(0.0)) } } prev = Some(q); } assert!(worst < 0.75, "seed {seed}: joint step {worst}"); }
}
/// Foot slide the way a viewer sees it: how many centimetres a loaded foot travels over the ground during one contact, flat and on slopes.
#[test] fn slide_per_contact() {
    let mut bad: Vec<String> = vec![]; for (name, x, z, c) in [("walk", 0.0, 1.5, false), ("ads", 0.0, 4.2, false), ("run", 0.0, 5.6, false), ("sprint", 0.0, 7.8, false), ("strafe", 5.6, 0.0, false), ("back", 0.0, -5.0, false), ("diag", 3.96, 3.96, false), ("crouch", 0.0, 3.0, true)] { for (slope, sx, sz) in [("flat", 0.0f32, 0.0f32), ("up 15", 0.0, 0.268), ("down 15", 0.0, -0.268), ("up 30", 0.0, 0.577), ("down 30", 0.0, -0.577), ("across 20", 0.364, 0.0)] {
        let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(x, 0.0, z), crouch: c, sprint: z > 7.0, ..g() }; let gr = move |x: f32, z: f32| x * sx - z * sz; let v = vec3(x, 0.0, -z); let v = v + Vec3::Y * gr(v.x, v.z); let mut w = Vec3::ZERO; let mut on: [Option<(Vec3, f32)>; 2] = [None; 2]; let (mut worst, mut sum, mut n, mut off) = (0.0f32, 0.0f32, 0, 0.0f32);
        for k in 0..360 { a.update(&i, DT, 0, &gr); w += v * DT; let pl = a.feet_planted(); for s in 0..2 { let l = pos(&a.joints[[J::ToeL, J::ToeR][s] as usize]); let t = w + l; if pl[s] { let e = on[s].get_or_insert((t, 0.0)); e.1 = e.1.max(vec2(t.x - e.0.x, t.z - e.0.z).length()); if k > 90 { off = off.max((l.y - gr(l.x, l.z) - 0.03).abs()) } } else if let Some((_, d)) = on[s].take() { if k > 90 { worst = worst.max(d); sum += d; n += 1 } } } }
        println!("contact {name:7} {slope:9} mean {:.2} cm  worst {:.2} cm  ball off the ground by up to {:.1} cm  ({n} contacts)", sum / n.max(1) as f32 * 100.0, worst * 100.0, off * 100.0); if worst > 0.02 { bad.push(format!("{name} {slope} {:.1} cm", worst * 100.0)) } } }
    assert!(bad.is_empty(), "slide over 2 cm: {bad:?}");
}
/// Running and sprinting must be two motions, the pick must stay out of the legs, and a start leans before the stride is up to speed.
#[test] fn sprint_is_its_own_run() {
    let seg = |p: Vec3, a: Vec3, b: Vec3| { let d = b - a; p.distance(a + d * saturate((p - a).dot(d) / d.length_squared())) }; let mut arms = [[0.0f32; 4]; 2]; let mut bad = vec![];
    for (n, (z, sp)) in [(5.6, false), (7.8, true)].into_iter().enumerate() { let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(0.0, 0.0, z), sprint: sp, hold: Hold::Pickaxe, ..g() }; run(&mut a, &i, 90); let (mut hi, mut lo, mut back, mut front, mut clear, mut cape, mut flex) = (-9.0f32, 9.0f32, -9.0f32, -9.0f32, 9.0f32, 0.0f32, (9.0f32, 0.0f32));
        for _ in 0..90 { a.update(&i, DT, 0, &flat); let h = pos(&a.joints[J::HandL as usize]); let s = pos(&a.joints[J::UpArmL as usize]); let e = pos(&a.joints[J::ForeArmL as usize]); hi = hi.max(h.y); lo = lo.min(h.y); front = front.max(s.z - h.z); back = back.max(h.z - s.z); let an = (e - s).angle_between(h - e); flex = (flex.0.min(an), flex.1.max(an)); let w = a.weapon_xform(); for q in PICK { let q = w.transform_point3(q); for (u, l, f) in [(J::ThighL, J::ShinL, J::FootL), (J::ThighR, J::ShinR, J::FootR)] { let p = |j: J| pos(&a.joints[j as usize]); clear = clear.min(seg(q, p(u), p(l))).min(seg(q, p(l), p(f))) } } let b = rot(&a.joints[J::Back2 as usize]) * -Vec3::Y; cape = cape.max(b.z.atan2(-b.y)); }
        arms[n] = [hi, lo, front, back]; println!("arms {} hand height {lo:.2}..{hi:.2} m, {front:.2} m ahead, {back:.2} m behind the shoulder, elbow {:.0}..{:.0} deg; pick to leg axis {clear:.3} m; cape {:.0} deg", if sp { "sprint" } else { "run" }, flex.0.to_degrees(), flex.1.to_degrees(), cape.to_degrees()); if clear < 0.20 { bad.push(format!("pick in the leg: {clear:.3} (sprint {sp})")) } }
    for (z, sp) in [(5.6, false), (7.8, true)] { let mut a = Animator::new(); run(&mut a, &AnimInput { hold: Hold::Pickaxe, ..g() }, 90); let mut o = String::new(); for k in 1..=48 { let v = z * saturate(k as f32 / if sp { 12.0 } else { 8.0 }); a.update(&AnimInput { vel_local: vec3(0.0, 0.0, v), sprint: sp, hold: Hold::Pickaxe, ..g() }, DT, 0, &flat); if [2, 4, 6, 9, 12, 18, 24, 36, 48].contains(&k) { let d = pos(&a.joints[J::Neck as usize]) - pos(&a.joints[J::Hips as usize]); o += &format!("  {}ms {:.0}deg {:.2}m", k * 1000 / 60, (-d.z).atan2(d.y).to_degrees(), pos(&a.joints[J::Hips as usize]).y) } } println!("start sprint {sp}: lean, hip height{o}") }
    if arms[1][0] - arms[0][0] < 0.05 { bad.push(format!("sprint hands rise no higher: {arms:?}")) } assert!(bad.is_empty(), "{bad:?}");
}

/// Landings and crouching against docs/FEEL.md MOV-6 to MOV-10: how deep, how soon, how long.
#[test] fn landings_match_the_table() { let mut bad = vec![]; let hip = |a: &Animator| pos(&a.joints[J::Hips as usize]).y;
    // fall height, dip range in cm, latest lowest point and recovery in ms (over 10 m the hips rest on their limit for a few frames), highest allowed low hand
    for (h, dip, low, rec, hand) in [(1.2f32, (6.0, 11.0), 84, 217, 9.0f32), (3.0, (11.0, 20.0), 84, 284, 9.0), (5.0, (15.0, 22.0), 84, 284, 9.0), (8.0, (26.0, 40.0), 134, 434, 0.45), (12.0, (28.0, 46.0), 167, 451, 0.45)] { let v = (2.0 * 24.0 * h).sqrt(); let mut a = Animator::new(); let base = AnimInput { hold: Hold::Rifle, ..g() }; run(&mut a, &base, 90); let y0 = hip(&a);
        for k in 0..(v / 24.0 / DT) as i32 { let t = k as f32 * DT; a.update(&AnimInput { vel_local: vec3(0.0, -24.0 * t, 0.0), grounded: false, time_in_air: t, ..base }, DT, 0, &flat); }
        let mut ys = vec![]; let mut lh = 9.0f32; for k in 0..45 { a.update(&AnimInput { land_impact: if k == 0 { v } else { 0.0 }, ..base }, DT, 0, &flat); ys.push(hip(&a)); lh = lh.min(pos(&a.joints[J::HandL as usize]).y) }
        let k = (0..45).fold(0, |b, k| if ys[k] < ys[b] { k } else { b }); let d = (y0 - ys[k]) * 100.0; let r = (k..45).find(|k| (y0 - ys[*k]) * 100.0 < d * 0.12 + 0.5).unwrap_or(99); let (tl, tr) = ((k + 1) * 1000 / 60, (r + 1) * 1000 / 60); println!("land {h} m at {v:.1} m/s: dip {d:.0} cm, lowest {tl} ms, recovered {tr} ms, left hand down to {lh:.2} m");
        if d < dip.0 || d > dip.1 || tl > low || tr > rec || lh > hand { bad.push(format!("{h} m: dip {d:.0} lowest {tl} recovered {tr} hand {lh:.2}")) } }
    for c in [true, false] { let mut a = Animator::new(); run(&mut a, &AnimInput { crouch: !c, hold: Hold::Rifle, ..g() }, 90); let y0 = hip(&a); let ys: Vec<f32> = (0..50).map(|_| { a.update(&AnimInput { crouch: c, hold: Hold::Rifle, ..g() }, DT, 0, &flat); hip(&a) }).collect(); let e = ys[49]; let ms = ((0..50).find(|k| ((ys[*k] - e) / (y0 - e)).abs() < 0.05).unwrap_or(99) + 1) * 1000 / 60; println!("crouch {c}: {y0:.2} to {e:.2} m, 95 % at {ms} ms"); if ms > 184 { bad.push(format!("crouch {c}: {ms} ms")) } }
    assert!(bad.is_empty(), "{bad:?}");
}

/// gear/pickaxe in mesh space (pal_gear guns/pickaxe.rs): centre of the maul face, tip of the pry blade, and points along the outline.
const MAUL: Vec3 = vec3(0.0, 0.432, 0.298);
const BLADE: Vec3 = vec3(0.0, 0.330, -0.367);
const PICK: [Vec3; 9] = [MAUL, vec3(0.0, 0.495, 0.27), vec3(0.0, 0.37, 0.27), vec3(0.0, 0.432, 0.15), vec3(0.0, 0.44, 0.0), vec3(0.0, 0.42, -0.20), BLADE, vec3(0.0, 0.25, 0.0), vec3(0.0, -0.22, 0.0)];
/// The owner's rule: the smashing part faces away from his body, at rest, on the move and at the moment of contact. The blade behind it stays out of his face.
#[test] fn the_maul_faces_away() { let mut bad: Vec<String> = vec![]; let gap = |a: &Animator| { let w = a.weapon_xform(); let c = pos(&a.joints[J::Chest as usize]); w.transform_point3(MAUL).distance(c) - w.transform_point3(BLADE).distance(c) };
    for (name, v, sp) in [("idle", 0.0, false), ("walk", 1.6, false), ("run", 5.6, false), ("sprint", 7.8, true)] { let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(0.0, 0.0, v), sprint: sp, hold: Hold::Pickaxe, ..g() }; run(&mut a, &i, 90); let (mut l, mut arm, mut trunk) = (9.0f32, 9.0f32, 9.0f32); for _ in 0..90 { a.update(&i, DT, 0, &flat); l = l.min(gap(&a)); let w = a.weapon_xform(); let p = |j: J| pos(&a.joints[j as usize]); let seg = |p: Vec3, a: Vec3, b: Vec3| { let d = b - a; p.distance(a + d * saturate((p - a).dot(d) / d.length_squared())) }; for q in PICK { let q = w.transform_point3(q); arm = arm.min(seg(q, p(J::UpArmR), p(J::ForeArmR))); trunk = trunk.min(seg(q, p(J::Hips), p(J::Chest))).min(seg(q, p(J::Chest), p(J::Neck))) } } println!("maul {name}: at least {l:.2} m further from the chest than the blade; tool {arm:.2} m from the upper arm bone, {trunk:.2} m from the spine"); if l <= 0.0 || arm < 0.13 || trunk < 0.24 { bad.push(format!("{name}: {l:.2}, arm {arm:.2}, spine {trunk:.2}")) } }
    let mut a = Animator::new(); run(&mut a, &AnimInput { hold: Hold::Pickaxe, ..g() }, 90); let mut face = 9.0f32;
    for n in 1..=120 { let t = n as f32 / 120.0; a.update(&AnimInput { hold: Hold::Pickaxe, action: ActionKind::Swing, action_t: t, action_seq: 1, ..g() }, 1.0 / 240.0, 0, &flat); let w = a.weapon_xform(); let h = pos(&a.joints[J::Head as usize]) + Vec3::Y * 0.10; for q in PICK { face = face.min(w.transform_point3(q).distance(h)) }
        if n == (SWING_HIT_T * 120.0).round() as i32 { let (m, b, l) = (w.transform_point3(MAUL), w.transform_point3(BLADE), gap(&a)); println!("maul contact: {l:.2} m further than the blade; face at {m:.2}, blade tip at {b:.2}"); if l <= 0.0 || m.z > b.z { bad.push(format!("contact: {l:.2}, face {m:.2}, blade {b:.2}")) } } }
    println!("maul swing: the tool comes within {face:.2} m of the head centre"); if face < 0.18 { bad.push(format!("tool in the face: {face:.2}")) } assert!(bad.is_empty(), "{bad:?}");
}
/// How much of an item the player sees past his own body, from the hip camera of pal_move (0.72 m right, 1.76 m up, BACK behind, level). 0..1.
fn seen(a: &Animator, item: &[Vec3]) -> f32 { let cam = vec3(0.72, 1.76, BACK); let p = |j: J| pos(&a.joints[j as usize]); let w = a.weapon_xform(); let up = Vec3::Y * 0.20;
    let body = [(p(J::Hips), p(J::Chest), 0.155f32), (p(J::Chest), p(J::Neck), 0.165), (p(J::Head), p(J::Head) + up, 0.115), (p(J::UpArmL), p(J::ForeArmL), 0.065), (p(J::ForeArmL), p(J::HandL), 0.055), (p(J::UpArmR), p(J::ForeArmR), 0.065), (p(J::ForeArmR), p(J::HandR), 0.055), (p(J::ThighL), p(J::ShinL), 0.085), (p(J::ThighR), p(J::ShinR), 0.085), (p(J::ShinL), p(J::FootL), 0.06), (p(J::ShinR), p(J::FootR), 0.06)];
    let free = |q: Vec3| (0..60).all(|k| { let x = cam.lerp(q, 0.60 + 0.39 * k as f32 / 60.0); body.iter().all(|(a, b, r)| { let d = *b - *a; x.distance(*a + d * saturate((x - *a).dot(d) / d.length_squared())) > *r }) });
    item.iter().filter(|q| free(w.transform_point3(**q))).count() as f32 / item.len() as f32 }
/// pal_move camera.rs BACK
const BACK: f32 = 4.5;
fn gun_points(stock: f32, muzzle: f32) -> Vec<Vec3> { (0..12).flat_map(|k| { let z = lerp(stock, -muzzle, k as f32 / 11.0); [vec3(0.0, 0.05, z), vec3(0.0, 0.10, z)] }).collect() }
/// Smallest angle in degrees between the item and the crosshair line (level view), for a camera `right` of the body axis, `h` up and `back` behind.
fn off_cross(a: &Animator, item: &[Vec3], right: f32, h: f32, back: f32) -> f32 { let w = a.weapon_xform(); item.iter().map(|q| { let d = w.transform_point3(*q) - vec3(right, h, back); d.angle_between(Vec3::NEG_Z).to_degrees() }).fold(180.0, f32::min) }
/// The player sees what he holds without aiming it, and it stays 3 degrees clear of the crosshair (agreed with 3C).
#[test] fn the_item_shows_past_the_body() { let mut bad = vec![]; for (hold, pts) in [(Hold::Pickaxe, PICK.to_vec()), (Hold::Rifle, gun_points(0.24, 0.52)), (Hold::Shotgun, gun_points(0.24, 0.60)), (Hold::Smg, gun_points(0.20, 0.30)), (Hold::Sniper, gun_points(0.24, 0.84)), (Hold::Launcher, gun_points(0.35, 0.50)), (Hold::Pistol, gun_points(0.03, 0.175))] { for (name, v, sp, cr, want) in [("idle", 0.0, false, false, 0.5), ("run", 5.6, false, false, 0.4), ("sprint", 7.8, true, false, 0.4), ("crouch", 0.0, false, true, 0.0), ("crouch walk", 2.4, false, true, 0.0)] { let mut a = Animator::new(); let i = AnimInput { vel_local: vec3(0.0, 0.0, v), sprint: sp, crouch: cr, hold, ..g() }; run(&mut a, &i, 90); let (mut sum, mut off, mut tight) = (0.0, 180.0f32, 180.0f32); let h = if cr { 1.24 } else { 1.76 };
        for _ in 0..60 { a.update(&i, DT, 0, &flat); sum += seen(&a, &pts) / 60.0; off = off.min(off_cross(&a, &pts, 0.72, h, BACK)); tight = tight.min(off_cross(&a, &pts, 0.36, h, 1.0)) } println!("seen {hold:?} {name}: {:.0} % past the body, {off:.1} deg from the crosshair, {tight:.1} deg with the back to a wall", sum * 100.0); let want = if matches!(hold, Hold::Launcher | Hold::Pistol) { 0.0 } else { want }; if sum < want || off < 3.0 { bad.push(format!("{hold:?} {name} {sum:.2} {off:.1}")) } } } assert!(bad.is_empty(), "{bad:?}"); }
