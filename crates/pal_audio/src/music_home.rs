//! The music of the lobby: one long quiet piece, and a voice for every friend who comes onto a disc.
use super::*;
/// chords of twenty bars; the lobby theme goes round them four times, each time told differently, so the voices of friends fit anywhere
const BAY: [Ch; 20] = [D, A_CS, BM, G, D_FS, G, EM, ASUS, G, A, FSM, BM, G, D_FS, EM, A, BM, G, D_FS, ASUS];
/// "Low Tide": the lobby. 80 bars at 90 (3 min 33 s), quiet. Keys alone (20) - strings of wire and a flute (20) - almost nothing, water-light (20) - everybody, still soft (20).
/// It ends on the chord that leads into its first bar, and nothing is struck on the seam but the first key, so nobody hears it come round.
pub(super) fn home() -> Score {
    let mut s = Score::new(90.0, 320.0, true, 0.0);
    // the theme of the Shoals, taken apart: a phrase, then room to think
    let air: [Line; 20] = [&[(74.0, 1.5), (73.0, 0.5), (69.0, 2.0)], &[(R, 1.0), (69.0, 0.5), (71.0, 0.5), (73.0, 2.0)], &[(74.0, 3.0), (R, 1.0)], &[(R, 4.0)], &[(R, 1.0), (69.0, 1.0), (74.0, 1.0), (78.0, 1.0)], &[(76.0, 1.5), (74.0, 0.5), (71.0, 2.0)], &[(67.0, 1.0), (71.0, 3.0)], &[(R, 4.0)],
        &[(79.0, 2.0), (78.0, 1.0), (74.0, 1.0)], &[(76.0, 3.0), (R, 1.0)], &[(R, 1.0), (73.0, 1.0), (76.0, 1.0), (73.0, 1.0)], &[(74.0, 4.0)], &[(71.0, 1.0), (74.0, 1.0), (79.0, 2.0)], &[(78.0, 1.5), (76.0, 0.5), (74.0, 2.0)], &[(76.0, 2.0), (71.0, 2.0)], &[(73.0, 3.0), (R, 1.0)], &[(R, 4.0)], &[(R, 2.0), (71.0, 1.0), (74.0, 1.0)], &[(69.0, 4.0)], &[(R, 4.0)]];
    let under: [Line; 20] = [&[(66.0, 4.0)], &[(64.0, 4.0)], &[(62.0, 4.0)], &[(62.0, 2.0), (59.0, 2.0)], &[(62.0, 4.0)], &[(62.0, 4.0)], &[(64.0, 4.0)], &[(62.0, 2.0), (61.0, 2.0)], &[(67.0, 4.0)], &[(64.0, 4.0)], &[(66.0, 4.0)], &[(66.0, 4.0)], &[(62.0, 4.0)], &[(69.0, 4.0)], &[(67.0, 4.0)], &[(64.0, 4.0)], &[(66.0, 4.0)], &[(67.0, 4.0)], &[(66.0, 4.0)], &[(64.0, 4.0)]];
    for q in 0..4usize { for (b, c) in BAY.iter().enumerate() {
        let t = ((q * 20 + b) * 4) as f32; let lull = b >= 18; let last = q == 3 && b >= 16;
        s.chord(I::Pad, t, &c.1, 4.2, [0.34, 0.42, 0.55, 0.45][q], 0.85);
        // left hand: root, fifth, tenth, in no hurry
        let root = if c.0 < 36.0 { c.0 + 12.0 } else { c.0 }; if q != 2 { s.hit(I::Keys, t, root, 3.6, 0.48, -0.15); if !lull { s.hit(I::Keys, t + 1.5, c.1[0], 2.0, 0.26, -0.1); s.hit(I::Keys, t + if b % 2 == 0 { 2.5 } else { 3.0 }, c.1[2], 1.5, 0.24, 0.1) } } else { s.hit(I::Keys, t, root, 3.8, 0.34, -0.15) }
        match q {
            0 => if b % 4 == 3 { for (k, j) in [(1.0, 1), (1.5, 2), (2.0, 3), (3.0, 2)] { s.hit(I::Keys, t + k, c.1[j] + 12.0, 1.2, 0.22, 0.35) } },
            1 => { let p = [[0, 2, 1, 3, 2, 1], [0, 1, 3, 2, 1, 2]][b % 2]; for (k, j) in p.iter().enumerate() { if lull && k > 2 { break } s.hit(I::Pluck, t + [0.0, 0.5, 1.5, 2.0, 3.0, 3.5][k], c.1[*j], 1.0, [0.42, 0.28, 0.34, 0.30, 0.34, 0.26][k], if k % 2 == 0 { -0.45 } else { 0.45 }) } s.add(I::Bass, t, low(c), 3.0, 0.34, 0.0) }
            2 => { if b % 2 == 0 { s.hit(I::Bell, t + 1.0, c.1[3] + 12.0, 2.0, 0.34, 0.5); s.hit(I::Bell, t + 2.5, c.1[1] + 12.0, 2.0, 0.24, -0.5) } if b % 4 == 1 { for (k, j) in [(0.5, 0), (1.0, 2), (2.0, 3)] { s.hit(I::Marim, t + k, c.1[j], 1.0, 0.30, -0.35) } } if b >= 8 { s.add(I::Voice, t, c.1[2], 3.8, 0.24, 0.1) } }
            _ => { for (k, j) in [(0.0, 0), (1.0, 2), (1.5, 3), (2.5, 1), (3.0, 2)] { if last && k > 1.0 { break } s.hit(I::Pluck, t + k, c.1[j], 1.0, 0.32, if j % 2 == 0 { -0.4 } else { 0.4 }) } if !last { s.add(I::Bass, t, low(c), 2.4, 0.38, 0.0); for k in 0..4 { s.hit(I::Shake, t + k as f32 + 0.5, 60.0, 0.1, 0.22, 0.3) } } }
        }
    } }
    s.tune(I::Keys, 0.0, &air, 0.62, 0.15, 0.0); s.tune(I::Flute, 80.0, &air, 0.46, 0.2, 0.0); s.tune(I::Str, 80.0, &under, 0.30, -0.35, 0.0);
    // third round: only the ends of the phrases come back, an octave up, as an echo
    for (b, m) in [(2.0, 86.0), (6.0, 83.0), (9.0, 88.0), (13.0, 86.0), (17.0, 86.0)] { s.hit(I::Keys, 160.0 + b * 4.0 + 2.0, m, 3.0, 0.30, 0.4); s.hit(I::Keys, 160.0 + b * 4.0 + 3.0, m - 5.0, 3.0, 0.22, -0.4) } s.tune(I::Str, 160.0, &under, 0.24, 0.3, -12.0);
    s.tune(I::Keys, 240.0, &air[..18], 0.55, -0.1, 0.0); s.tune(I::Str, 240.0, &under, 0.36, 0.35, 0.0); s.tune(I::Horn, 240.0 + 32.0, &[&[(62.0, 4.0)], &[(61.0, 4.0)], &[(61.0, 4.0)], &[(59.0, 4.0)], &[(59.0, 4.0)], &[(62.0, 4.0)], &[(59.0, 4.0)], &[(61.0, 4.0)]], 0.30, -0.3, 0.0);
    s
}
/// What each friend on a disc adds, over the same twenty bars: 2 a plucked answer off the beat, 3 a long line of strings and horn, 4 a small choir with bells and a light hand on a shaker.
pub(super) fn friend(n: u8) -> Score {
    let mut s = Score::new(90.0, 80.0, true, 0.0);
    for (b, c) in BAY.iter().enumerate() { let t = (b * 4) as f32; match n {
        2 => { let p: &[(f32, usize, f32)] = if b % 4 == 3 { &[(0.5, 3, 12.0), (1.0, 2, 12.0), (1.5, 1, 12.0), (2.5, 0, 12.0)] } else if b % 2 == 0 { &[(0.5, 1, 0.0), (1.25, 2, 0.0), (2.5, 3, 0.0), (3.25, 2, 0.0)] } else { &[(0.75, 2, 0.0), (1.5, 3, 0.0), (2.75, 1, 12.0)] }; for &(k, j, up) in p { s.hit(I::Marim, t + k, c.1[j] + up, 0.8, 0.62, -0.5); s.hit(I::Mute, t + k, c.1[j], 0.3, 0.38, -0.35) } }
        3 => {}
        _ => { s.add(I::Voice, t, c.1[3], 3.7, 0.50, 0.3); s.add(I::Voice, t, c.1[1], 3.7, 0.36, -0.3); for k in 0..8 { s.hit(I::Shake, t + k as f32 * 0.5, 60.0, 0.1, if k % 2 == 1 { 0.62 } else { 0.30 }, 0.45) } if b % 2 == 1 { s.hit(I::Bell, t + 1.5, c.1[2] + 24.0, 1.4, 0.40, 0.6); s.hit(I::Bell, t + 3.0, c.1[3] + 12.0, 1.4, 0.32, -0.6) } } } }
    if n == 3 { let line: [Line; 20] = [&[(69.0, 3.0), (71.0, 1.0)], &[(73.0, 4.0)], &[(71.0, 2.0), (69.0, 2.0)], &[(67.0, 4.0)], &[(66.0, 2.0), (69.0, 2.0)], &[(71.0, 4.0)], &[(74.0, 3.0), (71.0, 1.0)], &[(69.0, 4.0)], &[(71.0, 2.0), (74.0, 2.0)], &[(73.0, 4.0)], &[(69.0, 3.0), (68.0, 1.0)], &[(66.0, 4.0)], &[(67.0, 2.0), (71.0, 2.0)], &[(69.0, 4.0)], &[(67.0, 3.0), (66.0, 1.0)], &[(64.0, 4.0)], &[(66.0, 2.0), (69.0, 2.0)], &[(71.0, 4.0)], &[(69.0, 4.0)], &[(69.0, 3.0), (R, 1.0)]]; s.tune(I::Str, 0.0, &line, 0.60, 0.45, 0.0); s.tune(I::Horn, 0.0, &line, 0.34, 0.25, -12.0) }
    s
}
