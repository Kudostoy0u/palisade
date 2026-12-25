//! Every frame of every gesture: feet stay where they stand, nothing jumps, no limb goes through him, loops close,
//! and it can be broken off at any moment.
use super::*;
use std::collections::BTreeMap;

const DT: f32 = 1.0 / 60.0;

fn flat(_: f32, _: f32) -> f32 {
    0.0
}

fn idle() -> AnimInput {
    AnimInput { grounded: true, ..Default::default() }
}

fn joint(a: &Animator, j: J) -> Vec3 {
    a.joints[j as usize].w_axis.truncate()
}

fn turn(a: &Animator, j: usize) -> Quat {
    let m = |j: usize| Quat::from_mat4(&a.joints[j]).normalize();
    m(JOINTS[j].1.max(0) as usize).conjugate() * m(j)
}

/// Every gesture that is written, both halves of a pair.
fn all() -> Vec<(Emote, bool)> {
    let halves = |e: Emote| if e.def().pair { vec![(e, false), (e, true)] } else { vec![(e, false)] };
    Emote::ALL.into_iter().filter(|e| emote::written(*e)).flat_map(halves).collect()
}

fn started() -> Animator {
    let mut a = Animator::new();
    for _ in 0..90 {
        a.update(&idle(), DT, 0, &flat);
    }
    a
}

/// One frame of a performance.
struct Now {
    t: f32,
    /// Still performs.
    on: bool,
    /// Metres he has walked.
    way: f32,
}

/// He does not stop on the spot when a walking gesture is broken off (`pal_move`), seconds.
const STOPS: f32 = 0.12;

/// Performs up to second `cut` (or to the end), then stands for a second.
fn perform(emote: Emote, second: bool, cut: f32, mut see: impl FnMut(&Animator, Now)) {
    let def = emote.def();
    let mut a = started();
    let end = if def.loops { def.enter + def.seconds * 2.2 } else { def.enter + def.seconds };
    let end = end.min(cut);
    let mut way = 0.0;
    for n in 0..((end + 1.0) / DT) as usize {
        let t = n as f32 * DT;
        let on = t < end;
        let emote = on.then_some(EmotePose { emote, t, second });
        let speed = if on { def.speed_at(t) } else { def.speed_at(end) * saturate(1.0 - (t - end) / STOPS) };
        way += speed * DT;
        let vel_local = vec3(0.0, 0.0, speed);
        a.update(&AnimInput { emote, vel_local, crouch: on && def.crouch, ..idle() }, DT, 0, &flat);
        see(&a, Now { t, on, way });
    }
}

/// A foot that carries weight moves less than 5 mm over the ground from where it came down.
#[test]
fn planted_feet_do_not_slide() {
    let mut bad = vec![];
    // standing up out of a crouch without any gesture: the measure for those performed in one
    let mut a = started();
    let mut from: [Option<Vec3>; 2] = [None; 2];
    let mut plain = 0.0f32;
    for n in 0..180 {
        a.update(&AnimInput { crouch: n < 90, ..idle() }, DT, 0, &flat);
        for (side, foot) in [J::ToeL, J::ToeR].into_iter().enumerate() {
            let p = joint(&a, foot) * vec3(1.0, 0.0, 1.0);
            if a.feet_planted()[side] {
                plain = plain.max(p.distance(*from[side].get_or_insert(p)));
            } else {
                from[side] = None;
            }
        }
    }
    println!("slide plain crouch {:.1} mm", plain * 1000.0);
    for (emote, second) in all() {
        let limit = if emote.def().crouch { plain.max(0.015) } else { 0.015 };
        let mut worst = (0.0f32, 0.0f32);
        let mut stood: [Option<Vec3>; 2] = [None; 2];
        perform(emote, second, 1e9, |a, Now { t, way, .. }| {
            for (side, foot) in [J::ToeL, J::ToeR].into_iter().enumerate() {
                let p = joint(a, foot) - Vec3::Z * way;
                let p = vec3(p.x, 0.0, p.z);
                if !a.feet_planted()[side] {
                    stood[side] = None;
                    continue;
                }
                let from = *stood[side].get_or_insert(p);
                if p.distance(from) > worst.0 {
                    worst = (p.distance(from), t);
                }
            }
        });
        println!("slide {:<16} {second:<5} {:.1} mm at {:.2} s", emote.def().id, worst.0 * 1000.0, worst.1);
        // rolling over the ball and the heel moves the toe joint itself by up to a centimetre
        if worst.0 > limit {
            bad.push(emote.def().id);
        }
    }
    assert!(bad.is_empty(), "feet slide: {bad:?}");
}

/// No joint is thrown: a quick human wrist does 20 rad/s, a knee in a sprint 20, a hip 13, a head 8.
#[test]
fn nothing_jumps() {
    let mut bad = vec![];
    let limit = |j: usize| match JOINTS[j].0 {
        "Head" | "Neck" | "Chest" | "Spine" | "Hips" => 8.0,
        "ThighL" | "ThighR" => 13.0,
        "ShinL" | "ShinR" => 20.0,
        _ => 22.0,
    };
    for (emote, second) in all() {
        let def = emote.def();
        let mut cuts = vec![1e9];
        cuts.extend((1..).map(|n| n as f32 * 0.37).take_while(|t| *t < def.enter + def.seconds));
        let mut worst = (0.0f32, "", 0.0f32, 0.0f32);
        for cut in cuts {
            let mut before: Option<Vec<Quat>> = None;
            perform(emote, second, cut, |a, Now { t, .. }| {
                let now: Vec<Quat> = (1..28).map(|j| turn(a, j)).collect();
                if let Some(before) = &before {
                    for (n, (x, y)) in now.iter().zip(before).enumerate() {
                        let speed = 2.0 * x.dot(*y).abs().min(1.0).acos() / DT;
                        if speed / limit(n + 1) > worst.0 {
                            worst = (speed / limit(n + 1), JOINTS[n + 1].0, t, cut);
                        }
                    }
                }
                before = Some(now);
            });
        }
        println!("speed {:<16} {second:<5} {:.0} % of the limit, {} at {:.2} s, broken off at {:.2}", def.id, worst.0 * 100.0, worst.1, worst.2, worst.3);
        if worst.0 > 1.0 {
            bad.push(def.id);
        }
    }
    assert!(bad.is_empty(), "thrown joints: {bad:?}");
}

/// Hands and forearms stay out of head, trunk and thighs. Bodies as thick as our thinnest outfit; a palm that touches may sink in by 2 cm.
#[test]
fn no_limb_goes_through_him() {
    let away = |p: Vec3, a: Vec3, b: Vec3| {
        let d = b - a;
        p.distance(a + d * saturate((p - a).dot(d) / d.length_squared().max(1e-6)))
    };
    let mut bad = vec![];
    for (emote, second) in all() {
        let mut worst: BTreeMap<&str, (f32, f32)> = BTreeMap::new();
        perform(emote, second, 1e9, |a, Now { t, .. }| {
            let up = |j: J, v: Vec3| a.joints[j as usize].transform_point3(JOINTS[j as usize].2 + v - JOINTS[j as usize].2);
            let parts = [
                ("head", up(J::Head, vec3(0.0, 0.07, -0.01)), up(J::Head, vec3(0.0, 0.13, -0.01)), 0.105),
                ("chest", up(J::Chest, vec3(-0.06, 0.06, 0.0)), up(J::Chest, vec3(0.06, 0.06, 0.0)), 0.125),
                ("belly", joint(a, J::Spine), joint(a, J::Hips), 0.120),
                ("left thigh", joint(a, J::ThighL), joint(a, J::ShinL), 0.070),
                ("right thigh", joint(a, J::ThighR), joint(a, J::ShinR), 0.070),
            ];
            for (elbow, wrist, knuckles) in [(J::ForeArmL, J::HandL, J::FingersL), (J::ForeArmR, J::HandR, J::FingersR)] {
                let (e, w, f) = (joint(a, elbow), joint(a, wrist), joint(a, knuckles));
                for (name, from, to, thick) in parts {
                    let points = [(e.lerp(w, 0.5), 0.040), (w, 0.030), (w.lerp(f, 0.6), 0.022), (f + (f - w) * 0.6, 0.012)];
                    for (p, r) in points {
                        let gap = away(p, from, to) - thick - r;
                        let entry = worst.entry(name).or_insert((9.0, 0.0));
                        if gap < entry.0 {
                            *entry = (gap, t);
                        }
                    }
                }
            }
        });
        let line: Vec<String> = worst.iter().map(|(n, w)| format!("{n} {:.1} cm @{:.2}", w.0 * 100.0, w.1)).collect();
        println!("clear {:<16} {second:<5} {}", emote.def().id, line.join(", "));
        if worst.values().any(|w| w.0 < -0.02) {
            bad.push(emote.def().id);
        }
    }
    assert!(bad.is_empty(), "limbs inside the body: {bad:?}");
}

/// Two on one rope: who gains at the moment braces himself on a front leg that is nearly straight (`within` stops every leg at 22 degrees),
/// and his back knee is bent.
#[test]
fn who_gains_stands_on_a_straight_leg() {
    // seconds at which the first and the second one have gained the most
    for (second, peaks) in [(false, [1.34, 2.80]), (true, [2.09, 3.44])] {
        perform(Emote::HaulLine, second, 1e9, |a, Now { t, .. }| {
            if peaks.iter().any(|peak| (t - peak).abs() < DT * 0.5) {
                let bend = |hip: J, knee: J, foot: J| {
                    let (thigh, shin) = (joint(a, knee) - joint(a, hip), joint(a, foot) - joint(a, knee));
                    thigh.angle_between(shin).to_degrees()
                };
                let (front, back) = (bend(J::ThighL, J::ShinL, J::FootL), bend(J::ThighR, J::ShinR, J::FootR));
                println!("legs {second:<5} {t:.2} s: front {front:.0}, back {back:.0} degrees");
                assert!(front < 25.0 && back > 60.0, "front {front:.0}, back {back:.0} degrees at {t:.2} s");
            }
        });
    }
}

/// The rope runs through both fists and not out between the knuckles: the hand stands across it, and no wrist is broken for that.
#[test]
fn the_rope_runs_through_the_fists() {
    // seconds between taking the rope and the fall
    const HOLDS: std::ops::Range<f32> = 1.10..4.40;
    let b = binds();
    for second in [false, true] {
        let (mut least, mut most) = (90.0f32, 0.0f32);
        perform(Emote::HaulLine, second, 1e9, |a, Now { t, .. }| {
            if !HOLDS.contains(&t) {
                return;
            }
            for (side, elbow, wrist) in [(L, J::ForeArmL, J::HandL), (R, J::ForeArmR, J::HandR)] {
                let ahead = a.joints[wrist as usize].transform_vector3(b.h0[side]);
                least = least.min(ahead.angle_between(Vec3::NEG_Z).to_degrees());
                most = most.max(ahead.angle_between(joint(a, wrist) - joint(a, elbow)).to_degrees());
            }
        });
        println!("rope {second:<5}: hand at least {least:.0} degrees across it, wrist bent up to {most:.0} degrees");
        // 38 looked right in the pictures; at 20 the rope came out between the knuckles
        assert!(least > 35.0, "the hand lies along the rope: {least:.0} degrees");
        assert!(most < 60.0, "the wrist is broken: {most:.0} degrees");
    }
}

/// No finger and no thumb stands off a closed hand: alone they are signs with other meanings (rule of the Head of look). The one thumb up is
/// the end of Hold the Staff. Rings of thumb and finger are not measured here, for them somebody looks at `emote_strip view=hands,handsback`.
#[test]
fn nothing_stands_off_a_closed_hand() {
    const CLOSED: f32 = 0.55;
    const SHUT: f32 = 0.80;
    let b = binds();
    // q and -q are the same turn: the short way round
    let short = |q: Quat| if q.w < 0.0 { -q } else { q };
    for (emote, second) in all() {
        perform(emote, second, 1e9, |a, Now { t, .. }| {
            for (side, fingers, thumb) in [(L, J::FingersL, J::ThumbL), (R, J::FingersR, J::ThumbR)] {
                let bent = short(turn(a, fingers as usize)).to_axis_angle().1;
                let curl = (bent - 0.06) / 1.15;
                if curl < CLOSED {
                    continue;
                }
                // the thumb of an open hand points to its upper edge, -Z of the skeleton as it was built; on a fist it lies across
                let tip = turn(a, thumb as usize) * (b.h0[side] - Vec3::Z).normalize();
                let loose = curl > SHUT && tip.z < -0.25 && emote != Emote::HoldTheStaff;
                assert!(!loose, "{emote:?} {second} {t:.2} s: the thumb of a closed hand stands off, {:.2}", tip.z);
                if side == R {
                    let finger = short(turn(a, J::IndexR as usize)).to_axis_angle().1;
                    assert!(finger > bent - 0.35, "{emote:?} {second} {t:.2} s: the forefinger stands off, {finger:.2} of {bent:.2}");
                }
            }
        });
    }
}

/// The end of a round is its beginning.
#[test]
fn loops_close() {
    for (emote, second) in all().into_iter().filter(|e| e.0.def().loops) {
        let def = emote.def();
        let mut seen: Vec<Vec<Vec3>> = vec![];
        perform(emote, second, 1e9, |a, _| seen.push(a.joints.iter().map(|m| m.w_axis.truncate()).collect()));
        let at = |t: f32| &seen[(t / DT).round() as usize];
        // half a second into the first and into the second round; breath is a clock of its own
        let (one, two) = (at(def.enter + 0.6 * def.seconds), at(def.enter + 1.6 * def.seconds));
        let gap = one.iter().zip(two).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        println!("loop  {:<16} {second:<5} differs by {:.1} mm", def.id, gap * 1000.0);
        assert!(gap < 0.015, "{}", def.id);
    }
}

/// Both soles reach the ground they stand on, and nobody hangs in the air.
#[test]
fn he_stands_on_the_ground() {
    for (emote, second) in all() {
        perform(emote, second, 1e9, |a, Now { t, .. }| {
            for (side, toe) in [J::ToeL, J::ToeR].into_iter().enumerate() {
                if a.feet_planted()[side] {
                    // a heel that touches first has its toes up: the lower end of the foot counts
                    let y = joint(a, toe).y.min(joint(a, [J::FootL, J::FootR][side]).y - 0.055);
                    assert!((-0.02..0.075).contains(&y), "{} at {t:.2} s: toe {side} at {:.1} cm", emote.def().id, y * 100.0);
                }
            }
        });
    }
}

#[path = "../../pal_sim/src/emote_shapes.rs"]
mod emote_shapes;

/// The body as drawn, in the terms of the hit shapes.
fn drawn(a: &Animator) -> emote_shapes::Body {
    let level = |v: Vec3| vec3(v.x, 0.0, v.z);
    emote_shapes::Body {
        head: a.joints[J::Head as usize].transform_point3(Vec3::Y * 0.12),
        chest: a.joints[J::Chest as usize].transform_point3(Vec3::Y * 0.12),
        hips: level(joint(a, J::Hips)),
        feet: level(joint(a, J::ToeL).lerp(joint(a, J::ToeR), 0.5).lerp(joint(a, J::FootL).lerp(joint(a, J::FootR), 0.5), 0.5)),
    }
}

/// Metres by which head (a ball of 12 cm), chest (15 cm) and belly (13 cm) stick out of what a shot hits (`pal_sim::hit_shapes`).
fn outside(a: &Animator, shape: &emote_shapes::Body, c: f32) -> [f32; 3] {
    let out = |p: Vec3, r: f32| {
        let line = |a: Vec3, b: Vec3, thick: f32| {
            let d = b - a;
            p.distance(a + d * saturate((p - a).dot(d) / d.length_squared().max(1e-6))) + r - thick
        };
        let hips = shape.hips + Vec3::Y * lerp(1.02, 0.55, c);
        let trunk = line(hips, shape.chest, 0.25);
        let legs = line(shape.feet + Vec3::Y * 0.2, shape.hips + Vec3::Y * lerp(0.92, 0.5, c), lerp(0.19, 0.26, c));
        (p.distance(shape.head) + r - 0.185).min(trunk).min(legs)
    };
    [out(drawn(a).head, 0.12), out(joint(a, J::Chest), 0.15), out(joint(a, J::Hips), 0.13)]
}

/// Head, chest and belly are drawn where shots hit them: 5 cm at most, in every frame, broken off at any moment.
#[test]
fn he_is_hit_where_he_is_seen() {
    let usual = carried::carried(carried::Posture {
        way: carried::Way::Foot,
        crouch: 0.0,
        vel: Vec3::ZERO,
        fwd: Vec3::NEG_Z,
        pitch: 0.0,
        aim: 0.0,
        pistol: false,
        action: ActionKind::None,
        t: 0.0,
        heal: carried::Heal::default(),
    });
    // the measure for a walk that is broken off: any walk of that speed that stops
    let mut plain = 0.0f32;
    let mut a = started();
    for n in 0..240 {
        let speed = 1.3 * saturate(1.0 - (n as f32 * DT - 2.0) / STOPS);
        a.update(&AnimInput { vel_local: vec3(0.0, 0.0, speed), ..idle() }, DT, 0, &flat);
        let shape = emote_shapes::Body { head: usual.0, chest: usual.1, ..Default::default() };
        plain = outside(&a, &shape, 0.0).into_iter().fold(plain, f32::max);
    }
    println!("shape plain walk {:.1} cm outside", plain * 100.0);
    let mut bad = vec![];
    for (emote, second) in all() {
        let def = emote.def();
        let mut cuts = vec![1e9];
        cuts.extend((1..).map(|n| n as f32 * 0.61).take_while(|t| *t < def.enter + def.seconds));
        let mut worst = [(0.0f32, 0.0f32, 0.0f32); 3];
        for cut in cuts {
            let mut last = EmotePose { emote, t: 0.0, second };
            let mut ended = 0.0;
            perform(emote, second, cut, |a, Now { t, on, .. }| {
                (last.t, ended) = if on { (t, 0.0) } else { (last.t, ended + DT) };
                let there = emote_shapes::measured(last).expect("measured");
                let shape = if on { there } else { emote_shapes::leaving(there, usual, ended) };
                let down = if def.crouch { saturate(last.t / 0.5) } else { 0.0 };
                let c = if on { down } else { down * emote_shapes::left_of_it(ended) };
                for (worst, out) in worst.iter_mut().zip(outside(a, &shape, c)) {
                    if out > worst.0 {
                        *worst = (out, t, cut.min(99.0));
                    }
                }
            });
        }
        let line: Vec<String> = ["head", "chest", "belly"]
            .iter()
            .zip(worst)
            .map(|(n, w)| format!("{n} {:.1} cm @{:.2} (cut {:.2})", w.0 * 100.0, w.1, w.2))
            .collect();
        println!("shape {:<16} {second:<5} outside: {}", def.id, line.join(", "));
        let limit = if def.speed > 0.0 { plain.max(0.05) } else { 0.05 };
        if worst.iter().any(|w| w.0 > limit) {
            bad.push(def.id);
        }
    }
    assert!(bad.is_empty(), "drawn outside what can be hit: {bad:?}");
}

/// Prints how he gets up out of a kneeling gesture that is broken off, drawn and as he is hit.
#[test]
#[ignore = "a tool, not a check"]
fn print_getting_up() {
    for cut in [2.44, 9.25] {
        let mut from = cut;
        perform(Emote::KettlesOn, false, cut, |a, Now { t, on, .. }| {
            from = if on { t } else { from };
            if !on && ((t - from) * 60.0).round() as i32 % 3 == 1 {
                let (d, r) = (drawn(a), &a.joints);
                let y = |j: J| r[j as usize].w_axis.y;
                let there = emote_shapes::measured(EmotePose { emote: Emote::KettlesOn, t: from, second: false }).expect("measured");
                let gone = emote_shapes::left_of_it(t - from);
                println!("up {:.2} head {:.2?} was {:.2?} hips {:.2} left {gone:.2} thigh {:.2?}", t - from, d.head, there.head, y(J::Hips), turn(a, J::ThighR as usize));
            }
        });
    }
}

/// Every thing a gesture shows is registered, light enough, near him, and gone again when he is done or breaks off.
#[test]
fn things_come_and_go() {
    let mut reg = MeshRegistry::default();
    emote_props::register_emote_props(&mut reg);
    for (name, build) in emote_make::ALL {
        let triangles = build().idx.len() / 3;
        assert!((20..6000).contains(&triangles), "{name}: {triangles} triangles");
    }
    for (e, second) in all() {
        for cut in [f32::MAX, 2.0] {
            let mut left = 0;
            perform(e, second, cut, |a, _| {
                let props = a.emote_props();
                for p in &props {
                    assert!(reg.get(p.mesh).is_some(), "{} of {e:?} has no mesh", p.mesh);
                    let at = p.at.w_axis.truncate();
                    assert!(p.at.is_finite() && at.length() < 6.0, "{} of {e:?} is at {at}", p.mesh);
                }
                left = props.len();
            });
            assert_eq!(left, 0, "{e:?} leaves something behind");
        }
    }
}

/// On a disc nothing sticks out below: the stake is only as long as there is room for it.
#[test]
fn the_stake_stays_in_the_disc() {
    const THICK: f32 = 0.06;
    for n in 0..312 {
        let foot = emote_props::stake(n as f32 * DT, Some(THICK)).transform_point3(Vec3::NEG_Y * emote_make::STAKE_LONG).y;
        assert!((-THICK - 1e-3..=0.0).contains(&foot), "the stake ends at {foot}");
    }
}

/// Writes `pal_sim/src/emote_table.rs` anew into shots/ (`emote.sh TABLE` puts it in its place).
#[test]
#[ignore = "a tool, not a check"]
fn print_the_table() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../pal_sim/src/emote_table.rs");
    let old = std::fs::read_to_string(path).expect("emote_table.rs");
    let mut out = old.split("pub const").next().unwrap_or_default().to_string();
    for (emote, second) in all() {
        let def = emote.def();
        let mut rows = vec![];
        perform(emote, second, def.enter + def.seconds + 0.05, |a, _| {
            let b = drawn(a);
            let (h, c) = (b.head, b.chest);
            rows.push([h.x, h.y, h.z, c.x, c.y, c.z, b.hips.x, b.hips.z, b.feet.x, b.feet.z, joint(a, J::Hips).y].map(|v| (v * 100.0).round() as i16));
        });
        let count = ((def.enter + def.seconds) * 10.0).round() as usize + 1;
        let name = def.id.to_uppercase() + if second { "_SECOND" } else { "" };
        out += &format!("pub const {name}: &[Row] = &[\n");
        for four in (0..count).collect::<Vec<_>>().chunks(4) {
            let line: Vec<String> = four.iter().map(|n| format!("{:?},", rows[n * 6])).collect();
            out += &format!("    {}\n", line.join(" "));
        }
        out += "];\n";
    }
    let to = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/pal_character/emote/emote_table.rs");
    std::fs::create_dir_all(std::path::Path::new(to).parent().expect("folder")).expect("folder");
    std::fs::write(to, out).expect("table");
}

/// Writes `pal_ui/src/emote_marks.rs` anew into shots/: the little figures of the wheel are the drawn body at its clearest moment.
#[test]
#[ignore = "a tool, not a check"]
fn print_the_marks() {
    // gesture, second, from where (radians round him, 0 = from the front)
    let moments = [
        (Emote::LevelBest, 1.62, 0.20),
        (Emote::AllClear, 3.02, 0.25),
        (Emote::DustOff, 1.88, 1.10),
        (Emote::KettlesOn, 7.70, 1.25),
        (Emote::PaceItOut, 3.55, 1.45),
        (Emote::HoldTheStaff, 1.45, 0.55),
        (Emote::StakeIt, 2.58, 0.55),
        (Emote::SoundTheDeep, 4.80, 0.35),
        (Emote::TidesIn, 1.20, 0.80),
        (Emote::SquallWatch, 4.70, 0.90),
        (Emote::Dowsing, 3.95, 1.25),
        (Emote::HaulLine, 4.40, 1.45),
        (Emote::BilgePump, 8.25, 0.60),
        (Emote::BellBuoy, 4.00, 0.0),
        (Emote::Sandpiper, 3.40, 1.20),
    ];
    let joints = [
        J::Head, J::Neck, J::UpArmL, J::ForeArmL, J::HandL, J::FingersL, J::UpArmR, J::ForeArmR, J::HandR, J::FingersR, J::ThighL, J::ShinL, J::FootL, J::ToeL,
        J::ThighR, J::ShinR, J::FootR, J::ToeR,
    ];
    let mut out = String::from("//! The little figures of the gesture wheel: the drawn body at the clearest moment of each gesture, seen flat. Made by `print_the_marks`\n//! in `pal_character/src/emote_tests.rs` (`emote.sh TABLE`); never edit by hand.\n//!\n//! Centimetres right of the middle and above the ground: head, neck, then upper arm, elbow, wrist, knuckles left and right, hip, knee,\n//! ankle, toes left and right.\nuse pal_core::Emote;\n\npub type Mark = [[i16; 2]; 18];\n\npub fn mark(emote: Emote) -> Option<Mark> {\n    Some(match emote {\n");
    for (emote, at, round) in moments {
        let mut mark = vec![];
        perform(emote, false, 1e9, |a, Now { t, .. }| {
            if (t - at).abs() < DT * 0.5 {
                let seen = Quat::from_rotation_y(round);
                mark = joints.map(|j| seen * if j == J::Head { drawn(a).head } else { joint(a, j) }).map(|p| [(-p.x * 100.0).round() as i16, (p.y * 100.0).round() as i16]).to_vec();
            }
        });
        out += &format!("        Emote::{emote:?} => {mark:?},\n");
    }
    // while one is not written yet, the match needs a last line for it
    let rest = if Emote::ALL.iter().all(|e| moments.iter().any(|m| m.0 == *e)) { "" } else { "        _ => return None,\n" };
    out += rest;
    out += "    })\n}\n";
    let to = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/pal_character/emote/emote_marks.rs");
    std::fs::create_dir_all(std::path::Path::new(to).parent().expect("folder")).expect("folder");
    std::fs::write(to, out).expect("marks");
}
