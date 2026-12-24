//! Horizontal and sloped shells: floors, foundation, flat roof, gable roof slopes and ridge caps.
use super::geo::*;
use super::style::*;
use pal_core::*;

/// Roof slab thickness, measured square to the slope.
pub const RT: f32 = 0.24;
/// How far the verge overhangs a gable end. This part is inset inside the slab so it disappears into a neighbouring slope.
pub const VERGE: f32 = 0.36;
/// Slope angle: 2.5 rise over 5.0.
pub fn slope() -> f32 { 0.5f32.atan() }
/// Panel frame (x, up-slope distance q, -outward) -> roof space. The z = 0 plane is the line y = (z + 2.5) / 2.
fn frame() -> Mat4 { Mat4::from_translation(vec3(0.0, 0.0, -2.5)) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2 - slope()) }
/// Wall-sheet frame laid flat: side -1 becomes up, panel Y becomes +Z.
pub fn lay() -> Mat4 { Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2) }

pub fn roof_slope(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let (s, c) = slope().sin_cos(); let (q0, q1) = ((-0.5 + RT * s) / c, (5.0 + RT * s) / c); let (u0, u1) = (-0.5 / c, 5.0 / c); let fit = vec2(5.0, q1 - q0);
    g.xf(frame(), |g| {
        let r = p.roof; let (ay, segs) = match (st, lod) {
            (St::Suburb | St::Cabin | St::Brick, 0) => (true, laps(q0, q1, if st == St::Brick { 18 } else { 12 }, if st == St::Cabin { 0.034 } else { 0.026 }, -0.004, r, 0.05, 11)), (St::Suburb | St::Cabin | St::Brick, 1) => (true, laps(q0, q1, 6, 0.024, 0.0, r, 0.02, 11)),
            (St::Barn | St::Industrial, 0 | 1) => { let r = r.mat(Mat::MetalPainted); (false, ribs(-2.5, 2.5, 16, 0.1, 0.045, 0.034, r, r, 0.0, 12)) }, (St::Modern, 0 | 1) => (false, ribs(-2.5, 2.5, 8, 0.035, 0.0, 0.045, r, r.k(1.08), 0.03, 12)), _ => (true, flat(q0, q1, p.roof_far)) };
        let (a, b) = if ay { (-2.5, 2.5) } else { (q0, q1) }; g.sheet(&Sheet { side: -1.0, off: RT, along_y: ay, segs: &segs, c0: a, c1: b, holes: &[], cw: 0.0, clip: None, fit });
        let soff = if matches!(st, St::Cabin | St::Barn) { p.ceil } else { p.trim }; let w = -0.125 / c; let under = [seg(u0, 0.0, w, 0.0, soff), seg(w, 0.0, u1, 0.0, p.ceil)]; g.sheet(&Sheet { side: 1.0, off: 0.0, along_y: true, segs: &under, c0: -2.5, c1: 2.5, holes: &[], cw: -1.0, clip: None, fit });
        for sx in [-1.0f32, 1.0] { let inner = if sx > 0.0 { NX } else { PX }; let v = 2.5 + VERGE; /* runs 0.12 m under the sheet: the shadow pass skips faces turned from the sun, so light entering at a butt joint would reach the room */ g.board(vec3(sx * 2.38, q0, -RT + 0.02), vec3(sx * v, q1 - 0.01, -0.014), 0.0, inner, 0, p.roof_far);
            g.board(vec3(sx * v, q0 - 0.03, -RT + 0.008), vec3(sx * (v + 0.045), q1 - 0.005, -0.006), 0.014, inner, 0, p.trim) }
        if lod < 2 && !matches!(st, St::Modern | St::Suburb) { let n = 4; for i in 0..n { let x = -2.5 + 5.0 * (i as f32 + 0.5) / n as f32; g.board(vec3(x - 0.055, u0 + 0.03, 0.0), vec3(x + 0.055, u1 - 0.03, 0.15), 0.012, NZ, 0, p.beam) } if matches!(st, St::Barn | St::Industrial) { for q in [1.4, 3.2] { g.board(vec3(-2.5, q, 0.0), vec3(2.5, q + 0.12, 0.09), 0.0, NZ, NX | PX, p.beam) } } }
    });
    let top = q0 * s + RT * c; // slab end at the ridge, fascia at the eave
    g.quad([vec3(-2.5, 2.5, 2.5), vec3(2.5, 2.5, 2.5), vec3(2.5, 2.5 + RT / c, 2.5), vec3(-2.5, 2.5 + RT / c, 2.5)], Vec3::Z, p.raw);
    let f = |g: &mut G, x0: f32, x1: f32, i: f32, sq: u8| g.board(vec3(x0, -0.30 + i, -2.99), vec3(x1, top - 0.004 - i, -3.03 + i), 0.012, 0, sq, p.trim); f(&mut g, -2.5, 2.5, 0.0, NX | PX); let v = 2.5 + VERGE + 0.045; f(&mut g, -v, -2.5, 0.008, PX); f(&mut g, 2.5, v, 0.008, NX);
    if matches!(st, St::Suburb | St::Brick | St::Industrial) && lod < 2 { let n = if lod == 0 { 5 } else { 2 }; let q = if st == St::Industrial { CORAL } else if st == St::Brick { p.frame } else { CREAM.mat(Mat::MetalPainted) }; let gut = |g: &mut G, x0: f32, x1: f32, k: f32| { let cy = -0.045; let cz = -3.03 - 0.075; let prof: Vec<Vec2> = (0..=n).map(|i| { let a = std::f32::consts::PI * i as f32 / n as f32; vec2(cy - a.sin() * 0.085 * k, cz + a.cos() * 0.075 * k) }).collect(); g.sweep_x(&prof, x0, x1, q, false); g.quad([vec3(x0, cy + 0.002, cz - 0.06 * k), vec3(x1, cy + 0.002, cz - 0.06 * k), vec3(x1, cy + 0.002, cz + 0.06 * k), vec3(x0, cy + 0.002, cz + 0.06 * k)], Vec3::Y, DARK.k(0.7)) }; gut(&mut g, -2.5, 2.5, 1.0); gut(&mut g, -v + 0.01, -2.5, 0.94); gut(&mut g, 2.5, v - 0.01, 0.94) }
    if lod < 2 { g.bake(0.6, &MeshData::new()) } else { g.m }
}
pub fn roof_slope_shapes() -> Vec<Shape> {
    let a = slope(); let (s, c) = a.sin_cos(); let (q0, q1) = (-0.5 / c, 5.0 / c + 0.05); let q = (q0 + q1) * 0.5; let n = vec3(0.0, c, -s); vec![Shape::Box { c: vec3(0.0, 0.0, -2.5) + vec3(0.0, s, c) * q + n * RT * 0.5, h: vec3(2.5 + VERGE * 0.5, RT * 0.5, (q1 - q0) * 0.5), rot: Quat::from_rotation_x(-a) }]
}
pub fn roof_ridge(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let y = RT / slope().cos(); let metal = matches!(st, St::Barn | St::Industrial | St::Modern); let q = p.ridge; let w = if metal { 0.3 } else { 0.27 };
    let cap = |g: &mut G, x0: f32, x1: f32, k: f32, q: Paint| for s in [-1.0f32, 1.0] { g.sweep_x(&[vec2(y + 0.065 - k, 0.0), vec2(y + 0.065 - k - w * 0.5, s * (w - k)), vec2(y + 0.02 - w * 0.5, s * (w - k)), vec2(y - 0.02, 0.0)], x0, x1, q, false) };
    let v = 2.5 + VERGE + 0.05; cap(&mut g, -v, -2.49, 0.01, q); cap(&mut g, 2.49, v, 0.01, q);
    if metal || lod > 0 { cap(&mut g, -2.5, 2.5, 0.0, q); if metal && lod < 2 { g.board(vec3(-2.5, y + 0.03, -0.045), vec3(2.5, y + 0.105, 0.045), 0.02, NY, NX | PX, q.k(1.08)) } }
    else { let n = 10; for i in 0..n { let x = -2.5 + 5.0 * i as f32 / n as f32; let sh = q.k(1.0 + (math::hash2(i, 3, 5) - 0.5) * 0.12); g.xf(Mat4::from_translation(vec3(x, 0.0, 0.0)) * Mat4::from_rotation_z(-0.028), |g| cap(g, 0.0, 0.515, 0.0, sh)); } }
    // ridge beam: finishes the ceiling and covers the line where the two slabs meet
    let b = if matches!(st, St::Suburb | St::Modern) { p.ceil } else { p.beam }; g.board(vec3(-2.5, -0.11, -0.09), vec3(2.5, y - 0.03, 0.09), if lod == 0 { 0.012 } else { 0.0 }, PY, NX | PX, b);
    if lod < 2 { g.bake(0.4, &MeshData::new()) } else { g.m }
}
/// Ridge collider: a slim box; the slopes themselves carry the player.
pub fn roof_ridge_shapes() -> Vec<Shape> { vec![Shape::boxy(vec3(0.0, 0.19, 0.0), vec3(5.0, 0.24, 0.2))] }

/// Stairwell hole in plan (x, z).
pub const WELL: Rect = rect(-1.2, 1.2, -2.3, 2.3);
pub fn floor(st: St, lod: u8, well: bool) -> MeshData {
    if well && lod > 1 { return floor_far(st) }
    let p = pal(st); let mut late = G::new(lod); let mut g = G::new(lod); let holes = if well { vec![WELL] } else { vec![] }; let fit = vec2(5.0, 5.0); let cw = if well && lod == 0 { 0.05 } else { -1.0 };
    g.xf(lay(), |g| { let f = p.floor; let top: Vec<Seg> = if lod == 0 && st == St::Industrial { vec![seg(-2.5, -0.014, -2.482, 0.0, f.k(0.8)), seg(-2.482, 0.0, 2.482, 0.0, f), seg(2.482, 0.0, 2.5, -0.014, f.k(0.8))] } else { vec![seg(-2.5, 0.0, 2.5, 0.0, f)] };
        g.sheet(&Sheet { side: -1.0, off: 0.0, along_y: false, segs: &top, c0: -2.5, c1: 2.5, holes: &holes, cw, clip: None, fit }); g.sheet(&Sheet { side: 1.0, off: 0.25, along_y: true, segs: &flat(-2.5, 2.5, p.ceil), c0: -2.5, c1: 2.5, holes: &holes, cw, clip: None, fit }) });
    let e = 0.002; for (a, b, n) in [(vec2(-2.5, -2.5), vec2(2.5, -2.5), -Vec3::Z), (vec2(-2.5, 2.5), vec2(2.5, 2.5), Vec3::Z), (vec2(-2.5, -2.5), vec2(-2.5, 2.5), -Vec3::X), (vec2(2.5, -2.5), vec2(2.5, 2.5), Vec3::X)] { let k = |q: Vec2, y: f32| vec3(q.x, y, q.y) - n * e; g.quad([k(a, -0.25), k(b, -0.25), k(b, 0.0), k(a, 0.0)], n, if st == St::Modern || st == St::Industrial { p.raw } else { p.trim_in }) }
    if lod < 2 && matches!(st, St::Barn | St::Cabin | St::Brick | St::Industrial) { let n = 4; for i in 0..n { let x = -2.5 + 5.0 * (i as f32 + 0.5) / n as f32; if well && x.abs() < 1.25 { continue }
        if st == St::Industrial { g.board(vec3(x - 0.02, -0.25, -2.5), vec3(x + 0.02, -0.42, 2.5), 0.0, PY | NZ | PZ, 0, p.beam); g.board(vec3(x - 0.09, -0.42, -2.5), vec3(x + 0.09, -0.45, 2.5), 0.0, NZ | PZ, 0, p.beam) } else { g.board(vec3(x - 0.065, -0.25, -2.5), vec3(x + 0.065, -0.41, 2.5), 0.014, if lod > 0 { PY | NZ | PZ } else { PY }, NZ | PZ, p.beam) } } }
    if well { let w = WELL; let q = p.trim_in; let t = 0.03; let y1 = 0.012; // lining and guard rail on three sides; open where the stairs arrive (-Z)
        let ends = [NX | NZ | PZ, PX | NZ | PZ, NX | PX | PZ, NX | PX | NZ]; // in the slab or against the next board: left out from 32 m on
        for (k, (a, b)) in [(vec3(w.x0 - t, -0.27, w.y0 - t), vec3(w.x0 + t, y1, w.y1 + t)), (vec3(w.x1 - t, -0.27, w.y0 - t), vec3(w.x1 + t, y1, w.y1 + t)), (vec3(w.x0 + t, -0.27, w.y1 - t), vec3(w.x1 - t, y1, w.y1 + t)), (vec3(w.x0 + t, -0.27, w.y0 - t), vec3(w.x1 - t, 0.002, w.y0 + 0.01))].into_iter().enumerate() { g.board(a, b, 0.006, if lod > 0 { ends[k] } else { 0 }, 0, q) }
        if lod > 0 { super::misc::rail_plain(&mut late, st, &[vec3(w.x0, 0.0, w.y0), vec3(w.x0, 0.0, w.y1), vec3(w.x1, 0.0, w.y1), vec3(w.x1, 0.0, w.y0)]) } else { for (a, b) in [((w.x0, w.y1), (w.x0, w.y0)), ((w.x1, w.y1), (w.x1, w.y0)), ((w.x0, w.y1), (w.x1, w.y1))] { super::misc::railing(&mut late, st, vec3(a.0, 0.0, a.1), vec3(b.0, 0.0, b.1), true) } } }
    if lod < 2 { g.bake(0.5, &MeshData::new()).with(late.m) } else { g.m.with(late.m) }
}
/// `floor_stairwell` from 95 m on: a ring of four strips above and below and the slab's edge; the opening stays open, rail and lining are gone.
fn floor_far(st: St) -> MeshData {
    let p = pal(st); let mut g = G::new(2); let w = WELL; let edge = if st == St::Modern || st == St::Industrial { p.raw } else { p.trim_in };
    for (x0, x1, z0, z1) in [(-2.5, w.x0, -2.5, 2.5), (w.x1, 2.5, -2.5, 2.5), (w.x0, w.x1, -2.5, w.y0), (w.x0, w.x1, w.y1, 2.5)] { for (y, n, q) in [(0.0f32, Vec3::Y, p.floor), (-0.25, Vec3::NEG_Y, p.ceil)] { g.quad([vec3(x0, y, z0), vec3(x1, y, z0), vec3(x1, y, z1), vec3(x0, y, z1)], n, q) } }
    for k in 0..4 { let q = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_2); let e = 2.498; g.quad([q * vec3(-2.5, -0.25, -e), q * vec3(2.5, -0.25, -e), q * vec3(2.5, 0.0, -e), q * vec3(-2.5, 0.0, -e)], q * Vec3::NEG_Z, edge) }
    g.m
}
/// Slab boxes; guard rails are a bottom and a top bar so shots pass between the balusters but bodies do not.
pub fn floor_shapes(well: bool) -> Vec<Shape> {
    let b = |x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32| Shape::boxy(vec3((x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5), vec3(x1 - x0, y1 - y0, z1 - z0)); if !well { return vec![b(-2.5, 2.5, -2.5, 2.5, -0.25, 0.0)] }
    let w = WELL; let (r0, r1) = (0.84, 0.96); let (l0, l1) = (0.04, 0.14); let mut o = vec![b(-2.5, w.x0, -2.5, 2.5, -0.25, 0.0), b(w.x1, 2.5, -2.5, 2.5, -0.25, 0.0), b(w.x0, w.x1, -2.5, w.y0, -0.25, 0.0), b(w.x0, w.x1, w.y1, 2.5, -0.25, 0.0)]; for (a, c) in [(l0, l1), (r0, r1)] { o.extend([b(w.x0 - 0.04, w.x0 + 0.04, w.y0, w.y1, a, c), b(w.x1 - 0.04, w.x1 + 0.04, w.y0, w.y1, a, c), b(w.x0, w.x1, w.y1 - 0.04, w.y1 + 0.04, a, c)]) } o
}
pub fn foundation(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let f = p.found; let (a, b, y) = (2.5, 2.66, -0.012); // top sits a hair low so `floor` can lie on it; the chamfer carries it out past the wall face
    g.quad([vec3(-a, y, -a), vec3(a, y, -a), vec3(a, y, a), vec3(-a, y, a)], Vec3::Y, if f.mat == Mat::Concrete { f } else { p.stone });
    for i in 0..4 { let q = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2); let n = q * -Vec3::Z; let k = |x: f32, y: f32, z: f32| q * vec3(x, y, -z); g.quad([k(-a, y, a), k(a, y, a), k(b, y - 0.05, b), k(-b, y - 0.05, b)], (n + Vec3::Y * 2.0).normalize(), f.k(1.05));
        g.quad([k(-b, y - 0.05, b), k(b, y - 0.05, b), k(b, -0.34, b), k(-b, -0.34, b)], n, f); g.quad([k(-b, -0.34, b), k(b, -0.34, b), k(b + 0.03, -0.37, b + 0.03), k(-b - 0.03, -0.37, b + 0.03)], (n + Vec3::Y).normalize(), f.k(0.97)); g.quad([k(-b - 0.03, -0.37, b + 0.03), k(b + 0.03, -0.37, b + 0.03), k(b + 0.03, -1.5, b + 0.03), k(-b - 0.03, -1.5, b + 0.03)], n, f.k(0.9)) }
    if lod == 0 && matches!(st, St::Suburb | St::Cabin | St::Brick) { for i in 0..4 { let r = Mat4::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2); g.xf(r, |g| { let x = 1.45f32; g.board(vec3(x - 0.22, -0.3, -2.66), vec3(x + 0.22, -0.1, -2.69), 0.0, PZ, 0, DARK); for k in 0..3 { let y = -0.26 + k as f32 * 0.055; g.board(vec3(x - 0.18, y, -2.69), vec3(x + 0.18, y + 0.02, -2.7), 0.0, PZ, 0, DARK.k(1.4)) } } ) } }
    // splash and soil climb the footing: the deeper, the earthier
    for v in &mut g.m.verts { if v.n().y.abs() > 0.8 { continue } let d = math::smoothstep(0.05, 1.1, -v.pos[1]); let n = math::noise2p(vec2(v.pos[0] + v.pos[2], v.pos[1]) * 1.7, 0, 47) * 0.05; let k = [1.0 - d * 0.36 - n, 1.0 - d * 0.36 - n, 1.0 - d * 0.52 - n]; for c in 0..3 { v.col[c] = (v.col[c] as f32 * k[c]).clamp(0.0, 255.0) as u8 } }
    g.m
}
pub fn roof_flat(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let (yt, yb) = (0.25, -0.02);
    let deck = match st { St::Modern => fixed(Mat::Gravel, 226, 220, 206), St::Industrial => fixed(Mat::MetalPainted, 206, 200, 182), St::Brick | St::Suburb => fixed(Mat::Gravel, 200, 194, 190), St::Barn => fixed(Mat::MetalPainted, 158, 172, 180), St::Cabin => fixed(Mat::WoodPlanks, 150, 116, 86) };
    g.xf(lay(), |g| { let segs = if lod < 2 && !matches!(st, St::Modern) { ribs(-2.5, 2.5, 4, 0.05, if st == St::Cabin { 0.0 } else { 0.02 }, 0.014, deck, deck.k(0.93), 0.03, 21) } else { flat(-2.5, 2.5, deck) }; let up: Vec<Seg> = segs.iter().map(|s| Seg { d0: s.d0 - 0.014, d1: s.d1 - 0.014, ..*s }).collect(); let segs = if segs.len() > 1 { up } else { segs };
        g.sheet(&Sheet { side: -1.0, off: yt, along_y: false, segs: &segs, c0: -2.5, c1: 2.5, holes: &[], cw: 0.0, clip: None, fit: vec2(5.0, 5.0) }); g.sheet(&Sheet { side: 1.0, off: -yb, along_y: true, segs: &flat(-2.5, 2.5, p.ceil), c0: -2.5, c1: 2.5, holes: &[], cw: -1.0, clip: None, fit: vec2(5.0, 5.0) }) });
    // lip that hides the exposed half of the wall top; buried inside a neighbour or a parapet
    let l = 2.618; for i in 0..4 { let q = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2); let n = q * -Vec3::Z; let k = |x: f32, y: f32, z: f32| q * vec3(x, y, -z); let t = p.trim; let y1 = yt - 0.018; let r = 2.42; /* tucked under the deck: a butt joint lets a hair of sun into the room */ g.quad([k(-r, y1, r), k(r, y1, r), k(l, y1, l), k(-l, y1, l)], Vec3::Y, t); g.quad([k(-l, 0.002, l), k(l, 0.002, l), k(l, y1, l), k(-l, y1, l)], n, t) }
    if lod < 2 && matches!(st, St::Industrial | St::Brick | St::Barn | St::Cabin) { for i in 0..4 { let x = -2.5 + 5.0 * (i as f32 + 0.5) / 4.0; g.board(vec3(x - 0.06, yb, -2.5), vec3(x + 0.06, yb - 0.16, 2.5), 0.012, PY, NZ | PZ, p.beam) } }
    if lod < 2 { g.bake(0.5, &MeshData::new()) } else { g.m }
}
