//! Car radio: three stations, each one tune of our own that goes round for as long as the match lasts, whether or not anybody listens.
use super::*;
const E: Ch = (40.0, [56.0, 59.0, 64.0, 68.0]); const DM: Ch = (38.0, [57.0, 62.0, 65.0, 69.0]); const BB: Ch = (34.0, [58.0, 62.0, 65.0, 70.0]); const F: Ch = (41.0, [57.0, 60.0, 65.0, 69.0]); const CC: Ch = (36.0, [55.0, 60.0, 64.0, 67.0]);
const EM9: Ch = (40.0, [55.0, 59.0, 62.0, 66.0]); const CM7: Ch = (36.0, [55.0, 59.0, 64.0, 67.0]); const AM9: Ch = (33.0, [55.0, 60.0, 64.0, 71.0]); const B7S: Ch = (35.0, [57.0, 61.0, 64.0, 69.0]); const GM7: Ch = (31.0, [54.0, 59.0, 62.0, 66.0]);
/// 1, "Shoals Radio": 28 bars at 112, A major. Windows down: strummed strings, hand claps, a marimba that whistles along.
fn shoals() -> Score {
    let mut s = Score::new(112.0, 112.0, true, 0.0); let prog = [A, D, A, E, A, D, E, A, FSM, D, A, E, FSM, D, E, E, D, E, FSM, A, D, E, A, A, D, A, E, E];
    for (b, c) in prog.iter().enumerate() { let t = b as f32 * 4.0; let full = b >= 8; let thin = (16..20).contains(&b);
        // strum: down, down-up, up-down-up
        for (k, up, v) in [(0.0, false, 0.62), (1.0, false, 0.50), (1.5, true, 0.42), (2.5, true, 0.52), (3.0, false, 0.46), (3.5, true, 0.40)] { if thin && k > 1.2 { continue } for i in 0..4 { let j = if up { 3 - i } else { i }; s.hit(I::Pluck, t + k + i as f32 * 0.035, c.1[j] + if b % 8 == 7 { 12.0 } else { 0.0 }, 0.6, v, -0.35) } }
        let r = low(c); for (k, m, d) in [(0.0, 0.0, 0.9), (1.5, 7.0, 0.45), (2.0, 12.0, 0.7), (3.0, 7.0, 0.45), (3.5, if b % 4 == 3 { -1.0 } else { 4.0 }, 0.4)] { s.add(I::Bass, t + k, r + m, d, 0.66, 0.0) }
        s.hit(I::Kick, t, 36.0, 0.3, 0.75, 0.0); s.hit(I::Kick, t + 2.5, 36.0, 0.3, 0.6, 0.0); if !thin { s.hit(I::Clap, t + 1.0, 60.0, 0.1, 0.62, 0.15); s.hit(I::Clap, t + 3.0, 60.0, 0.1, 0.66, 0.15) } for k in 0..8 { s.hit(I::Shake, t + k as f32 * 0.5 + if k % 2 == 1 { 0.05 } else { 0.0 }, 60.0, 0.1, if k % 2 == 1 { 0.7 } else { 0.4 }, 0.4) }
        if full && b % 4 == 3 { s.fill(t + 3.0, 4, 57.0, 0.5) } }
    let tune: [Line; 8] = [&[(76.0, 0.5), (73.0, 0.5), (76.0, 0.5), (78.0, 1.0), (76.0, 0.5), (R, 1.0)], &[(R, 0.5), (74.0, 0.5), (78.0, 0.5), (81.0, 1.0), (78.0, 0.5), (74.0, 1.0)], &[(73.0, 0.5), (76.0, 1.0), (73.0, 0.5), (69.0, 1.5), (R, 0.5)], &[(71.0, 0.5), (73.0, 0.5), (71.0, 0.5), (68.0, 1.5), (R, 1.0)],
        &[(R, 0.5), (69.0, 0.5), (73.0, 0.5), (76.0, 1.0), (81.0, 1.5)], &[(80.0, 0.5), (78.0, 1.0), (74.0, 0.5), (78.0, 1.0), (R, 1.0)], &[(76.0, 0.5), (74.0, 0.5), (73.0, 0.5), (71.0, 1.0), (74.0, 0.5), (71.0, 1.0)], &[(69.0, 2.5), (R, 1.5)]];
    s.tune(I::Marim, 0.0, &tune, 0.95, 0.3, 0.0); let up: [Line; 8] = [&[(81.0, 1.5), (80.0, 0.5), (78.0, 1.0), (73.0, 1.0)], &[(74.0, 1.0), (78.0, 0.5), (74.0, 0.5), (69.0, 2.0)], &[(73.0, 1.5), (71.0, 0.5), (73.0, 1.0), (76.0, 1.0)], &[(71.0, 3.0), (R, 1.0)], &[(81.0, 1.5), (83.0, 0.5), (85.0, 1.0), (81.0, 1.0)], &[(78.0, 1.5), (76.0, 0.5), (74.0, 2.0)], &[(76.0, 0.5), (78.0, 0.5), (80.0, 1.0), (83.0, 2.0)], &[(80.0, 1.0), (76.0, 2.5), (R, 0.5)]];
    s.tune(I::Flute, 32.0, &up, 0.75, 0.25, 0.0); s.tune(I::Marim, 80.0, &tune[4..], 0.9, 0.3, 0.0); s.tune(I::Flute, 96.0, &up[4..7], 0.55, -0.2, 0.0); s
}
/// 2, "Night Survey": 18 bars at 72, E minor. Lamps on wet road: electric piano, a round bass, brushes, somebody far away on a flute.
fn night() -> Score {
    let mut s = Score::new(72.0, 72.0, true, 0.0); let prog = [EM9, CM7, AM9, B7S, EM9, CM7, GM7, B7S, CM7, GM7, AM9, EM9, CM7, B7S, EM9, AM9, CM7, B7S];
    for (b, c) in prog.iter().enumerate() { let t = b as f32 * 4.0; for (k, v, d) in [(0.0, 0.62, 1.4), (1.67, 0.42, 0.8), (2.67, 0.46, 1.2)] { for (j, m) in c.1.iter().enumerate() { if k > 1.0 && j == 0 { continue } s.hit(I::Keys, t + k + j as f32 * 0.02, *m, d, v, -0.25 + 0.15 * j as f32) } }
        let r = low(c); for (k, m, d) in [(0.0, 0.0, 1.5), (1.67, 0.0, 0.3), (2.0, 7.0, 1.2), (3.67, if b % 2 == 0 { 10.0 } else { -1.0 }, 0.3)] { s.add(I::Bass, t + k, r + m, d, 0.60, 0.0) }
        s.chord(I::Pad, t, &c.1[1..], 4.0, 0.32, 0.8); s.hit(I::Kick, t, 36.0, 0.3, 0.55, 0.0); s.hit(I::Kick, t + 2.33, 36.0, 0.3, 0.38, 0.0); s.hit(I::Rim, t + 1.0, 60.0, 0.1, 0.42, 0.2); s.hit(I::Rim, t + 3.0, 60.0, 0.1, 0.48, 0.2); for k in 0..4 { s.hit(I::Shake, t + k as f32, 60.0, 0.1, 0.34, 0.35); s.hit(I::Shake, t + k as f32 + 0.67, 60.0, 0.1, 0.5, 0.35) } }
    let solo: [Line; 8] = [&[(R, 1.0), (78.0, 0.67), (79.0, 0.33), (78.0, 0.67), (74.0, 1.33)], &[(71.0, 2.67), (R, 1.33)], &[(R, 0.67), (72.0, 0.33), (76.0, 1.0), (79.0, 0.67), (78.0, 1.33)], &[(76.0, 1.0), (73.0, 2.0), (R, 1.0)], &[(71.0, 0.67), (74.0, 0.33), (78.0, 2.0), (76.0, 1.0)], &[(74.0, 0.67), (71.0, 0.33), (67.0, 2.0), (R, 1.0)], &[(R, 1.0), (66.0, 0.67), (69.0, 0.33), (74.0, 1.0), (71.0, 1.0)], &[(73.0, 3.0), (R, 1.0)]];
    s.tune(I::Flute, 16.0, &solo, 0.55, 0.2, 0.0); s.tune(I::Keys, 48.0, &solo[..4], 0.62, 0.25, 12.0); s
}
/// 3, "Salvage FM": 32 bars at 140, D minor. The yard plays: hull plates, chain and pipe for drums, a bass that saws, short brass.
fn salvage() -> Score {
    let mut s = Score::new(140.0, 128.0, true, 0.0); let prog = [DM, DM, F, CC, DM, DM, BB, CC];
    for b in 0..32usize { let c = &prog[b % 8]; let t = b as f32 * 4.0; let sec = b / 8; let gap = b % 16 == 15;
        for k in 0..4 { if !(gap && k > 1) { s.hit(I::Kick, t + k as f32, 36.0, 0.3, 0.85, 0.0) } }
        let r = low(c); for (k, m) in [(0.0, 0.0), (0.75, 0.0), (1.5, 12.0), (2.0, 0.0), (2.75, 0.0), (3.25, 7.0), (3.5, 10.0)] { if gap && k > 1.6 { break } s.hit(I::Pulse, t + k, r + m, 0.35, 0.85, 0.0) }
        // plate, pipe, chain
        for (k, m, v, p) in [(0.5, 62.0, 0.5, -0.5), (1.0, 50.0, 0.9, 0.1), (1.75, 69.0, 0.45, 0.5), (2.5, 62.0, 0.55, -0.5), (3.0, 50.0, 0.95, 0.1), (3.5, 74.0, 0.4, 0.5), (3.75, 69.0, 0.5, 0.5)] { if sec == 0 && k % 1.0 != 0.0 { continue } s.hit(I::Clank, t + k, m + if b % 2 == 1 && m > 60.0 { 3.0 } else { 0.0 }, 0.3, v, p) }
        if sec >= 1 { s.hit(I::Clap, t + 1.0, 60.0, 0.1, 0.6, 0.0); s.hit(I::Clap, t + 3.0, 60.0, 0.1, 0.65, 0.0); for k in 0..8 { s.hit(I::Shake, t + k as f32 * 0.5 + 0.25, 60.0, 0.1, 0.45, 0.4) } }
        if sec != 2 { for (k, v) in [(0.0, 0.7), (1.5, 0.55), (2.25, 0.5)] { if b % 2 == 0 || k > 0.0 { s.chord(I::Brass, t + k, &c.1[1..], 0.22, v, 0.5) } } } else { s.chord(I::Trem, t, &c.1[1..], 3.8, 0.6, 0.6) }
        if gap { s.fill(t + 2.0, 8, 62.0, 0.9); s.add(I::Swell, t + 1.0, 60.0, 3.0, 0.6, 0.0) } if b % 16 == 0 { s.add(I::Crash, t, 60.0, 1.0, 0.7, 0.2) } }
    let riff: [Line; 4] = [&[(74.0, 0.5), (R, 0.25), (74.0, 0.25), (77.0, 0.5), (74.0, 0.5), (72.0, 0.5), (69.0, 0.5), (R, 1.0)], &[(R, 0.5), (69.0, 0.5), (72.0, 0.5), (74.0, 1.0), (72.0, 0.5), (69.0, 1.0)], &[(77.0, 0.5), (R, 0.25), (77.0, 0.25), (81.0, 0.5), (79.0, 0.5), (77.0, 0.5), (76.0, 0.5), (72.0, 1.0)], &[(76.0, 1.0), (79.0, 0.5), (76.0, 0.5), (72.0, 1.0), (R, 1.0)]];
    for q in [8.0, 12.0, 24.0, 28.0] { s.tune(I::Brass, q * 4.0, &riff, 0.75, 0.1, 0.0); s.tune(I::Pluck, q * 4.0, &riff, 0.7, -0.2, -12.0) } s.tune(I::Horn, 64.0, &[&[(69.0, 4.0)], &[(74.0, 4.0)], &[(72.0, 4.0)], &[(76.0, 4.0)], &[(77.0, 4.0)], &[(74.0, 4.0)], &[(74.0, 2.0), (77.0, 2.0)], &[(79.0, 4.0)]], 0.6, 0.2, 0.0); s
}
/// The tune of a station, 1 to 3, as a small speaker gives it: one channel, no low bass, a little nose.
pub fn station(n: u8) -> S {
    let m = mixdown(match n { 1 => shoals(), 2 => night(), _ => salvage() }, 1.1);
    let one: Vec<f32> = m.l.iter().zip(&m.r).map(|(a, b)| (a + b) * 0.5).collect();
    // two laps through the filters, the second one is kept: no seam
    let n = one.len(); let two = S(one.iter().chain(&one).copied().collect());
    S(two.hp(120.0).lp(7800.0).pk(1500.0, 0.8, 3.0).0.split_off(n))
}
