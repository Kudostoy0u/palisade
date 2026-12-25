//! Loose hair in numbers, on the real outfits that have some, moved by the real animator.
use crate::{hair::*, rig::skinned, Wind};
use glam::*;
use pal_character::Animator;
use pal_core::{mesh::{MeshData, SkinAttr}, skeleton::*, AnimInput, Hold, MoveMode};
use std::sync::{Arc, OnceLock};

const DT: f32 = 1.0 / 60.0;
/// Outfits known to have loose hair: Kilnhand (two scarf ends), Fetch (a tail of broad locks), Leadline (a tail breaking to the left) and Dulse
/// (long and open). `outfits` finds every other one by itself, so that a new outfit is tested as soon as it exists.
const HAIRY: [usize; 4] = [2, 6, 7, 8];

struct Outfit { name: &'static str, plain: MeshData, rig: Arc<HairRig> }
fn outfits() -> &'static [Outfit] {
    static ALL: OnceLock<Vec<Outfit>> = OnceLock::new();
    ALL.get_or_init(|| {
        let names = pal_character::body::OUTFIT_NAMES;
        let one = |i: usize| { let lods = pal_character::body::levels(i); let rig = HairRig::new(&lods)?; Some((i, Outfit { name: names[i], plain: lods[0].clone(), rig: Arc::new(rig) })) };
        let (found, all): (Vec<usize>, Vec<Outfit>) = (0..names.len()).filter_map(one).unzip();
        println!("hair: outfits {found:?} have some");
        assert!(HAIRY.iter().all(|i| found.contains(i)), "{found:?}");
        all
    })
}

/// Somebody with hair who does what `f` says, second by second.
struct Actor { anim: Animator, hair: Hair, at: Vec3, yaw: f32, t: f32 }
impl Actor {
    fn new(o: &Outfit) -> Actor { Actor { anim: Animator::new(), hair: Hair::new(o.rig.clone()), at: Vec3::ZERO, yaw: 0.0, t: 0.0 } }
    fn step(&mut self, i: &AnimInput, wind: Wind, detail: f32, dt: f32) {
        self.yaw += i.yaw_rate * dt;
        let turn = Quat::from_rotation_y(self.yaw);
        self.at += turn * vec3(i.vel_local.x, i.vel_local.y, -i.vel_local.z) * dt;
        if i.grounded { self.at.y = 0.0 }
        self.t += dt;
        self.anim.update(&AnimInput { yaw: self.yaw, ..*i }, dt, 0, &|_, _| 0.0);
        self.hair.update(&Wearer { palette: &self.anim.palette, root: Mat4::from_rotation_translation(turn, self.at), wind, time: self.t, detail, worn: &[] }, dt);
    }
    /// Time goes on for the hair alone, in still air.
    fn hold(&mut self, dt: f32) { self.t += dt; self.hair.update(&Wearer { palette: &self.anim.palette, root: Mat4::from_rotation_translation(Quat::from_rotation_y(self.yaw), self.at), wind: Wind::CALM, time: self.t, detail: 1.0, worn: &[] }, dt) }
    /// Farthest distance of a point of the hair from where the head alone would carry it, metres.
    fn away(&self) -> f32 {
        let head = self.anim.palette[J::Head as usize];
        (0..self.hair.rig().clumps()).flat_map(|c| { let rest = self.hair.rig().line(c); self.hair.points(c).iter().zip(rest).map(move |(p, r)| p.distance(head.transform_point3(*r))).collect::<Vec<_>>() }).fold(0.0, f32::max)
    }
    /// The last links, degrees: how far they point behind the plumb line on average, the highest one above level, and how much they differ.
    fn tips(&self) -> (f32, f32, f32) {
        let links: Vec<Vec3> = (0..self.hair.rig().clumps()).filter_map(|c| match self.hair.points(c) { [.., a, b] => Some((*b - *a).normalize_or(Vec3::NEG_Y)), _ => None }).collect();
        let back: Vec<f32> = links.iter().map(|d| d.z.atan2(-d.y).to_degrees()).collect();
        let mean = back.iter().sum::<f32>() / back.len().max(1) as f32;
        let up = links.iter().map(|d| d.y.asin().to_degrees()).fold(f32::MIN, f32::max);
        (mean, up, (back.iter().map(|b| (b - mean) * (b - mean)).sum::<f32>() / back.len().max(1) as f32).sqrt())
    }
    /// The points of the hair as drawn, as the head sees them.
    fn in_head(&self) -> Vec<Vec3> { (0..self.hair.rig().clumps()).flat_map(|c| self.hair.drawn(c).to_vec()).collect() }
    /// How far a strand has swung in front of its own root, toward the face, further than it lies at rest, metres.
    fn before_the_root(&self) -> f32 {
        let rig = self.hair.rig();
        let ahead = |c: usize| { let rest = rig.line(c); let root = rest.first().map_or(0.0, |p| p.z); self.hair.drawn(c).iter().zip(rest).map(move |(p, r)| (root - p.z) - (root - r.z).max(0.0)).fold(0.0, f32::max) };
        (0..rig.clumps()).map(ahead).fold(0.0, f32::max)
    }
    /// How deep the hair is in head, neck, shoulders or back, deeper than at rest, metres, and in which joint's part.
    fn inside(&self, drawn: bool) -> (f32, u8) { self.within(drawn, |b| b.joint != J::Back1 as u8) }
    /// The same for the ribbons that swing on the back.
    fn in_ribbons(&self) -> f32 { self.within(false, |b| b.joint == J::Back1 as u8).0 }
    fn within(&self, drawn: bool, which: impl Fn(&crate::Capsule) -> bool) -> (f32, u8) {
        let rig = self.hair.rig(); let mut worst = (0.0f32, 0u8);
        let depth = |c: &crate::Capsule, m: Mat4, p: Vec3| { let (a, b) = (m.transform_point3(c.a), m.transform_point3(c.b)); let ab = b - a; let t = ((p - a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0); c.ra + (c.rb - c.ra) * t - p.distance(a + ab * t) };
        for c in 0..rig.clumps() { let head = self.anim.palette[J::Head as usize]; let line: Vec<Vec3> = if drawn { self.hair.drawn(c).iter().map(|p| head.transform_point3(*p)).collect() } else { self.hair.points(c).to_vec() }; for (p, r) in line.iter().zip(rig.line(c)).skip(1) { for b in rig.bodies().iter().filter(|b| which(b)) { let deep = depth(b, self.anim.palette[b.joint as usize], *p) - depth(b, Mat4::IDENTITY, *r).max(0.0); if deep > worst.0 { worst = (deep, b.joint) } } } }
        worst
    }
    fn palette(&self) -> Vec<Mat4> { self.anim.palette.iter().chain(self.hair.bones().0).copied().collect() }
}
fn ground(z: f32) -> AnimInput { AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, z), ..Default::default() } }
fn sprint() -> AnimInput { AnimInput { sprint: true, ..ground(7.8) } }

/// A little of everything a match asks for.
fn round(t: f32) -> AnimInput {
    match t {
        t if t < 1.0 => ground(0.0),
        t if t < 2.5 => sprint(),
        t if t < 3.2 => { let s = t - 2.5; AnimInput { grounded: false, time_in_air: s, vel_local: vec3(0.0, 8.0 - 24.0 * s, 7.0), ..Default::default() } }
        t if t < 3.6 => AnimInput { land_impact: if t < 3.22 { 8.0 } else { 0.0 }, ..ground(5.0) },
        t if t < 4.4 => AnimInput { crouch: true, slide: t - 3.6 + DT, ..ground(9.0) },
        t if t < 5.4 => AnimInput { yaw_rate: 6.0, ..ground(3.0) },
        t if t < 6.4 => AnimInput { crouch: true, aim_pitch: -0.9, ..ground(1.5) },
        t if t < 8.4 => AnimInput { mode: MoveMode::Skydive, time_in_air: 3.0, vel_local: vec3(0.0, -22.0, 26.0), ..Default::default() },
        t if t < 9.4 => AnimInput { mode: MoveMode::Skydive, time_in_air: 3.0, vel_local: vec3(0.0, -50.0, 6.0), ..Default::default() },
        t if t < 10.9 => AnimInput { mode: MoveMode::Glide, vel_local: vec3(3.0, -5.0, 16.0), ..Default::default() },
        _ => ground(0.0),
    }
}

#[test]
fn every_loose_vertex_hangs_on_a_link_and_nothing_else_changes() {
    for o in outfits() {
        println!("hair {}: {} clumps, {} bones, {} bodies", o.name, o.rig.clumps(), o.rig.extra(), o.rig.bodies().len());
        assert!((2..=8).contains(&o.rig.clumps()) && JN + o.rig.extra() < 128);
        let (mut loose, mut same) = (0, 0);
        for (a, b) in o.plain.skin.iter().zip(&o.rig.lods[0].skin) {
            assert_eq!(b.weights.iter().map(|w| *w as u32).sum::<u32>(), 255);
            if a.joints == b.joints && a.weights == b.weights { same += 1 } else { loose += 1; assert!(b.joints.iter().zip(&b.weights).all(|(j, w)| *w == 0 || *j == J::Head as u8 || a.joints.contains(j) || (JN..JN + o.rig.extra()).contains(&(*j as usize)))) }
        }
        assert!(loose > 80 && same > loose, "{loose} loose, {same} as they were");
        for m in &o.rig.lods { assert!(m.skin.iter().all(|s| s.joints.iter().zip(&s.weights).all(|(j, w)| *w == 0 || (*j as usize) < JN + o.rig.extra()))) }
    }
    for short in [1, 3] { assert!(HairRig::new(&pal_character::body::levels(short)).is_none(), "outfit {short} has no loose hair") }
}

#[test]
fn hangs_as_modelled_when_nothing_happens() {
    let mut bad = vec![];
    for o in outfits() {
        // the pose it was modelled in
        let mut hair = Hair::new(o.rig.clone());
        let bind = vec![Mat4::IDENTITY; JN];
        for f in 0..180 { hair.update(&Wearer { palette: &bind, root: Mat4::IDENTITY, wind: Wind::CALM, time: f as f32 * DT, detail: 1.0, worn: &[] }, DT) }
        let off = (0..o.rig.clumps()).flat_map(|c| hair.points(c).iter().zip(o.rig.line(c)).map(|(p, r)| p.distance(*r)).collect::<Vec<_>>()).fold(0.0, f32::max);
        if !(off < 0.002) { bad.push(format!("{}: {off}", o.name)) }
        // and in somebody standing about
        let mut a = Actor::new(o);
        for _ in 0..180 { a.step(&ground(0.0), Wind::CALM, 1.0, DT) }
        println!("hair {}: {:.1} mm from its place as modelled, {:.1} mm with the head as he holds it, {:.1} mm inside", o.name, off * 1e3, a.away() * 1e3, a.inside(true).0 * 1e3);
        for _ in 0..60 { a.hold(DT) }
        let before = a.hair.points(0).to_vec();
        a.hold(DT);
        let crawl = before.iter().zip(a.hair.points(0)).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max) / DT;
        println!("hair {}: {crawl:.3} m/s in a held pose", o.name);
        if !(crawl < 0.005) { bad.push(format!("{}: {crawl} m/s at rest", o.name)) }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn trails_in_the_sprint_and_settles_soon_after_the_stop() {
    let mut bad = vec![];
    for o in outfits() {
        let mut a = Actor::new(o);
        for _ in 0..120 { a.step(&sprint(), Wind::CALM, 1.0, DT) }
        let (mut low, mut high) = (f32::MAX, 0.0f32);
        let (mut trail, mut steep, mut spread) = (0.0f32, f32::MIN, 0.0f32);
        for _ in 0..60 {
            a.step(&sprint(), Wind::CALM, 1.0, DT); low = low.min(a.away()); high = high.max(a.away());
            let (back, up, apart) = a.tips(); trail += back / 60.0; steep = steep.max(up); spread += apart / 60.0;
        }
        // on average no hair stands out like a board: level would be 90
        if !((20.0..85.0).contains(&trail)) { bad.push(format!("{}: tips at {trail} degrees", o.name)) }
        println!("hair {}: in the sprint the tips point {trail:.0} degrees behind the plumb line, {steep:.0} above level at most, {spread:.0} apart", o.name);
        // he stops within 0.1 s; from then on he holds the pose, so that only the hair still moves
        for f in 1..=6 { a.step(&ground(7.8 * (1.0 - f as f32 / 6.0)), Wind::CALM, 1.0, DT) }
        let after: Vec<Vec<Vec3>> = (0..120).map(|_| { a.hold(DT); a.in_head() }).collect();
        let still = after.last().cloned().unwrap_or_default();
        if !(a.before_the_root() < 0.045) { bad.push(format!("{}: hair before the face after the stop", o.name)) }
        let mean = |now: &[Vec3]| now.iter().zip(&still).map(|(a, b)| a.distance(*b)).sum::<f32>() / now.len().max(1) as f32;
        let settled = after.iter().rposition(|now| mean(now) > 0.020).map_or(0.0, |f| (f + 1) as f32 * DT);
        // a single strand may go on creeping off a shoulder, but not so that anybody sees it move
        let fast = |w: &[Vec<Vec3>]| w[0].iter().zip(&w[1]).any(|(a, b)| a.distance(*b) > 0.15 * DT);
        let last = after.windows(2).rposition(fast).map_or(0.0, |f| (f + 2) as f32 * DT);
        // swings: how often the tip that moves most turns round, counting only turns of more than 5 mm
        let tip = (0..still.len()).max_by(|a, b| after[0][*a].distance(still[*a]).total_cmp(&after[0][*b].distance(still[*b]))).unwrap_or(0);
        let way = (after[0][tip] - still[tip]).normalize_or(Vec3::X);
        let (mut swings, mut side) = (0, 1.0f32);
        for now in &after { let x = (now[tip] - still[tip]).dot(way); if x * side < -0.005 { swings += 1; side = -side } }
        println!("hair {}: {swings} visible swings after the stop", o.name);
        if swings > 2 { bad.push(format!("{}: {swings} swings", o.name)) }
        println!("hair {}: hangs still {settled:.2} s after the stop, no strand visibly moving after {last:.2} s", o.name);
        if !(settled < 0.42 && last < 1.0) { bad.push(format!("{}: {settled} {last}", o.name)) }
        // as a share of its length: clearly in the wind; 1.17 is the bend a chain allows, reached by light scarf ends and by hair that lies on a leaning back
        let long = (0..o.rig.clumps()).map(|c| o.rig.line(c).windows(2).map(|w| w[0].distance(w[1])).sum::<f32>()).fold(0.0, f32::max);
        println!("hair {}: sprint {:.0} to {:.0} mm from its place, {:.0} mm long", o.name, low * 1e3, high * 1e3, long * 1e3);
        if !((0.15..1.17).contains(&(high / long))) { bad.push(format!("{}: {high} of {long}", o.name)) }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn stays_out_of_the_body_and_never_jumps() {
    let mut bad = vec![];
    for o in outfits() {
        let mut a = Actor::new(o);
        let (mut deep, mut fast, mut far) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32), 0.0f32);
        let mut face = 0.0f32;
        let (mut last, mut part): (Vec<Vec3>, u8) = (vec![], 0);
        let (mut slide, mut ribbons) = (0.0f32, 0.0f32);
        let mut crossing = 0;
        while a.t < 12.0 {
            let t = a.t;
            a.step(&round(t), Wind::default(), 1.0, DT);
            if (3.6..4.4).contains(&t) { slide = slide.max(a.inside(true).0) } crossing += (a.inside(true).0 > 0.020) as usize; let (d, joint) = a.inside(false); if d > deep.0 { deep = (d, t); part = joint }
            far = far.max(a.away());
            ribbons = ribbons.max(a.in_ribbons());
            let now = a.in_head();
            face = face.max(a.before_the_root());
            if t > 0.1 { let v = last.iter().zip(&now).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max) / DT; if v > fast.0 { fast = (v, t) } }
            last = now;
        }
        println!("hair {}: {:.1} mm into the body (joint {part}) at {:.2} s, {:.1} m/s against the head at {:.2} s, {:.0} mm away at most; in {crossing} of 720 pictures a strand is on its way over a shoulder or arm; {:.1} mm in the slide", o.name, deep.0 * 1e3, deep.1, fast.0, fast.1, far * 1e3, slide * 1e3);
        println!("hair {}: {:.0} mm in front of its own root at most, {:.0} mm into ribbons", o.name, face * 1e3, ribbons * 1e3);
        // a ribbon is cloth and gives way, a body does not
        if !(ribbons < 0.020) { bad.push(format!("{}: {ribbons} m into ribbons", o.name)) }
        if !(face < 0.080) { bad.push(format!("{}: {face} m toward the face", o.name)) }
        if !(deep.0 < 0.012) { bad.push(format!("{}: {deep:?}", o.name)) }
        if !(crossing <= 12) { bad.push(format!("{}: {crossing} pictures with hair in the body", o.name)) }
        if !(fast.0 < 9.0) { bad.push(format!("{}: {fast:?}", o.name)) }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Whoever's hair flies at rest stands in a breeze: tail and flags move all the time, visibly, and not in step.
#[test]
fn a_flying_tail_and_its_flags_never_stand_still_in_a_breeze() {
    let o = outfits().iter().find(|o| o.name == "Fetch").expect("Fetch");
    let mut a = Actor::new(o);
    let flags: Vec<(Vec3, Vec3)> = o.rig.flags().collect();
    println!("gale Fetch: {} flags, {:?} mm long", flags.len(), flags.iter().map(|(r, e)| (r.distance(*e) * 1e3) as i32).collect::<Vec<_>>());
    // for every flag the vertex at its end
    let mesh = &o.rig.lods[0];
    let own = |i: usize| move |s: &SkinAttr| s.joints.iter().zip(&s.weights).any(|(j, w)| *w > 0 && *j as usize == JN + o.rig.clumps() * LINKS + i * 2 + 1);
    let ends: Vec<usize> = flags.iter().enumerate().map(|(i, (_, end))| (0..mesh.verts.len()).filter(|v| own(i)(&mesh.skin[*v])).min_by(|x, y| mesh.verts[*x].p().distance(*end).total_cmp(&mesh.verts[*y].p().distance(*end))).expect("a flag has an end")).collect();
    let place = |palette: &[Mat4], v: usize| { let (p, s) = (mesh.verts[v].p(), &mesh.skin[v]); (0..4).map(|k| palette[s.joints[k] as usize].transform_point3(p) * (s.weights[k] as f32 / 255.0)).sum::<Vec3>() };
    let mut tracks: Vec<Vec<Vec3>> = vec![vec![]; ends.len() + 1];
    for f in 0..1320 {
        a.step(&ground(0.0), Wind::default(), 1.0, DT);
        if f < 120 { continue }
        let count = o.rig.clumps();
        tracks[0].push((0..count).filter_map(|c| a.hair.points(c).last().copied()).sum::<Vec3>() / count as f32);
        let palette = a.palette();
        for (track, v) in tracks[1..].iter_mut().zip(&ends) { track.push(place(&palette, *v)) }
    }
    // the farthest two places within a stretch of time, the least over all stretches
    let least = |t: &[Vec3], frames: usize| t.windows(frames).step_by(10).map(|w| w.iter().step_by(4).flat_map(|a| w.iter().step_by(4).map(move |b| a.distance(*b))).fold(0.0, f32::max)).fold(f32::MAX, f32::min);
    let mut bad = vec![];
    for (i, t) in tracks.iter().enumerate() {
        let (two, one) = (least(t, 120), least(t, 60));
        println!("gale Fetch: {} goes {:.0} mm in any two seconds, {:.0} mm in any one", if i == 0 { "tail".into() } else { format!("flag {i}") }, two * 1e3, one * 1e3);
        if !(two > if i == 0 { 0.10 } else { 0.05 }) { bad.push(format!("{i}: {two}")) }
    }
    assert!(tracks.iter().any(|t| least(t, 60) > 0.03), "a second in which nothing moves");
    // up and down: how alike two of them are, 1 = in step
    let heights: Vec<Vec<f32>> = tracks.iter().map(|t| { let mean = t.iter().map(|p| p.y).sum::<f32>() / t.len() as f32; t.iter().map(|p| p.y - mean).collect() }).collect();
    let alike = |a: &[f32], b: &[f32]| { let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>(); dot(a, b) / (dot(a, a) * dot(b, b)).sqrt().max(1e-9) };
    let pairs: Vec<f32> = heights.windows(2).map(|w| alike(&w[0], &w[1])).collect();
    let most = pairs.iter().copied().fold(f32::MIN, f32::max);
    // no pendulum: shifted by any time up to three seconds, the tail's way never repeats itself
    let again = (45..180).map(|s| alike(&heights[0][s..], &heights[0][..heights[0].len() - s])).fold(f32::MIN, f32::max);
    println!("gale Fetch: neighbours alike {pairs:.2?}, the tail repeats itself {again:.2}");
    assert!(bad.is_empty() && most < 0.6 && again < 0.9, "{bad:?} {most} {again}");
    // aiming, all of it stays on the left of her head and shoulders: the sight is on the right
    let mut right = f32::MIN;
    for f in 0..900 {
        a.step(&AnimInput { ads: 1.0, hold: Hold::Rifle, ..ground(0.0) }, Wind::default(), 1.0, DT);
        if f < 60 { continue }
        let palette = a.palette();
        let neck = palette[J::Head as usize].transform_point3(o.rig.line(0)[0]);
        let hair = (0..o.rig.clumps()).filter_map(|c| a.hair.points(c).last().copied());
        right = hair.chain(ends.iter().map(|v| place(&palette, *v))).map(|p| p.x - neck.x).fold(right, f32::max);
    }
    println!("gale Fetch: aiming, an end comes {:.0} mm to the right of the knot of her hair at most", right * 1e3);
    assert!(right < 0.10, "{right}");
    // calm air moves nothing
    for _ in 0..180 { a.step(&ground(0.0), Wind::CALM, 1.0, DT) }
    assert!(a.away() < 0.05, "{} m in calm air", a.away());
}

#[test]
fn far_away_it_hangs_as_the_ordinary_outfit() {
    for o in outfits() {
        let mut a = Actor::new(o);
        for _ in 0..90 { a.step(&sprint(), Wind::default(), 0.0, DT) }
        let (plain, ours) = (skinned(&o.plain, &a.anim.palette), skinned(&o.rig.lods[0], &a.palette()));
        let d = plain.verts.iter().zip(&ours.verts).map(|(a, b)| a.p().distance(b.p())).fold(0.0, f32::max);
        println!("hair {}: far version within {:.0} mm of the ordinary one", o.name, d * 1e3);
        assert!(d < 0.05, "{}: {d}", o.name);
    }
}

#[test]
fn same_input_same_hair_and_bad_input_does_no_harm() {
    let o = outfits().iter().find(|o| o.name == "Dulse").expect("Dulse");
    let run = || { let mut a = Actor::new(o); while a.t < 5.0 { let t = a.t; a.step(&round(t), Wind::default(), 1.0, DT) } a };
    let (mut a, b) = (run(), run());
    assert_eq!(a.hair.bones().0, b.hair.bones().0);
    let nan = Mat4::from_cols_array(&[f32::NAN; 16]);
    a.hair.update(&Wearer { palette: &a.anim.palette, root: nan, wind: Wind::default(), time: 0.0, detail: 1.0, worn: &[] }, DT);
    a.hair.update(&Wearer { palette: &[], root: Mat4::IDENTITY, wind: Wind::default(), time: 0.0, detail: 1.0, worn: &[] }, DT);
    a.hair.update(&Wearer { palette: &a.anim.palette, root: Mat4::IDENTITY, wind: Wind::default(), time: f32::NAN, detail: f32::NAN, worn: &[] }, f32::NAN);
    a.step(&ground(0.0), Wind::default(), 1.0, 0.0);
    a.step(&ground(0.0), Wind::default(), 1.0, 0.4);
    assert!(a.hair.bones().0.iter().all(|m| m.is_finite()));
    assert!(HairRig::new(&[]).is_none() && HairRig::new(&[MeshData::default()]).is_none());
}

#[test]
fn a_dozen_heads_cost_next_to_nothing() {
    let o = outfits().iter().find(|o| o.name == "Dulse").expect("Dulse");
    let mut all: Vec<Actor> = (0..12).map(|_| Actor::new(o)).collect();
    for a in &mut all { for _ in 0..30 { a.step(&sprint(), Wind::default(), 1.0, DT) } }
    let mut ms: Vec<f32> = (0..200).map(|_| { let t = std::time::Instant::now(); for a in &mut all { a.t += DT; a.hair.update(&Wearer { palette: &a.anim.palette, root: Mat4::from_translation(Vec3::NEG_Z * a.t * 7.8), wind: Wind::default(), time: a.t, detail: 1.0, worn: &[] }, DT) } t.elapsed().as_secs_f32() * 1e3 }).collect();
    ms.sort_by(f32::total_cmp);
    println!("hair: 12 heads {:.3} ms", ms[100]);
    assert!(ms[100] < 0.35 * 4.0, "{} ms", ms[100]); // this machine is slower than a player's and runs other tests beside this one
}
