//! Region `plain`: Windsock Field, the wind plains. Area (x; z): -950..-480; 130..620. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//! The idea: the ground has a grain. Everything is laid along the one wind of the shader. A `Lee` is a bank with its wall on the sheltered side: seen from the
//! wind it is lawn, seen against the wind it is cover. `region()` is what the island uses; `region_new()` is the new layout until it is switched over.
#![allow(dead_code)]
use crate::out::Info;
use crate::building::*;
use crate::plan::*;
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Where the wind goes (the shader's `wind.xy`, bearing 124 degrees) and the direction across it.
pub const WIND: Vec2 = vec2(0.8304, 0.5572);
pub const ACROSS: Vec2 = vec2(-0.5572, 0.8304);
/// Field coordinates: `a` metres upwind and `b` metres across from this point.
const O: Vec2 = vec2(-600., 468.);
fn at(a: f32, b: f32) -> Vec2 { O - WIND * a + ACROSS * b }
fn ab(p: Vec2) -> Vec2 { let d = p - O; vec2(-d.dot(WIND), d.dot(ACROSS)) }
/// Yaw that turns a mesh's front (-Z) downwind / into the wind; yaw that lays its X axis along the wind.
fn downwind() -> f32 { (-WIND.x).atan2(-WIND.y) }
fn upwind() -> f32 { WIND.x.atan2(WIND.y) }
fn along() -> f32 { -WIND.y.atan2(WIND.x) }
/// Runway and yards: level ground at 12 m, never mown or painted.
pub const RUNWAY: (Vec2, Vec2) = (vec2(-785., 353.), vec2(-542., 373.));
const APRON: (Vec2, Vec2) = (vec2(-735., 315.), vec2(-608., 353.));

// ---- the lees ----
/// Wall through `c` across the wind, drop 1.5 m. `ramp` = metres of bank on the windward side.
/// `panels`: one letter per 2.5 m panel, seen from the front from right to left: a = timber, b = chalk blocks.
struct Lee { c: Vec2, ramp: f32, panels: &'static str }
const DROP: f32 = 1.5;
const STEP: f32 = -1.45;
/// Share of the drop that is heaped up; the rest is dug out in front of the wall. Cut equals fill, so the land around keeps its level.
const HEAP: f32 = 0.55;
const fn lee(a: f32, b: f32, ramp: f32, panels: &'static str) -> Lee { Lee { c: vec2(O.x - WIND.x * a + ACROSS.x * b, O.y - WIND.y * a + ACROSS.y * b), ramp, panels } }
/// First file, second file, the broken third file, beyond the Drain, the gate towards plain road. No two alike in length, spacing or make.
const LEES: [Lee; 17] = [
    lee(0., -14., 9., "aaaaab"), lee(27., -18.5, 11., "aaaaaaa"), lee(50., -11.5, 9., "bba"),
    lee(11., 17.5, 8., "bbbb"), lee(39., 21.5, 10., "aaaaa"), lee(63., 17.5, 9., "aaaaaba"),
    lee(-5., 50., 7., "ab"), lee(12., 48., 8., "aab"), lee(15.5, 61.5, 7., "aa"), lee(37., 51.5, 10., "aaaaabaa"), lee(60., 48., 8., "aba"), lee(50., 73.5, 8., "bbb"),
    lee(97., -8., 9., "aaab"), lee(105., 19., 10., "aabaa"), lee(125., 34., 8., "aab"),
    lee(-28., -38., 8., "aaab"), lee(-36., -12., 8., "aab")];
/// These three carry the mown ring on their crest. It can only be read from above, and a locker stands under each of them.
const RINGED: [usize; 3] = [1, 9, 13];
impl Lee {
    fn half(&self) -> f32 { self.panels.len() as f32 * 1.25 }
    /// Metres along the wind (+ = sheltered side) and across it.
    fn local(&self, p: Vec2) -> Vec2 { let d = p - self.c; vec2(d.dot(WIND), d.dot(ACROSS)) }
    /// Change of the ground's height at p.
    fn delta(&self, p: Vec2) -> f32 {
        let q = self.local(p); let e = q.y.abs() - self.half(); if e > 4.0 || q.x < -self.ramp - 1.0 || q.x > 8.0 { return 0.0 } let end = 1.0 - smoothstep(-0.2, 3.6, e);
        // the step itself lies 1.4 m behind the wall's face, under the turf of the panel: on a 1 m lattice the slope of the step then ends before the timber
        if q.x < STEP { DROP * HEAP * end * (1.0 - smoothstep(3.0, self.ramp, -q.x)) } else { -DROP * (1.0 - HEAP) * end * (1.0 - smoothstep(0.25, 1.0, q.x / 8.0)) } }
    fn foot(&self, b: f32) -> f32 { natural(self.c + ACROSS * b) - DROP * (1.0 - HEAP) }
}
/// The Drain: a kinked trench from the fair to the shore, 1.9 m deep, 2 m wide at the bottom, sides a man can walk up anywhere.
const DRAIN: [Vec2; 5] = [vec2(75., -13.), vec2(80., -4.), vec2(87., 9.), vec2(78., 36.), vec2(81., 60.)];
fn drain(p: Vec2) -> f32 {
    let q = ab(p); let (mut d, mut s, mut run) = (f32::MAX, 0.0, 0.0); for w in DRAIN.windows(2) { let l = w[1] - w[0]; let t = ((q - w[0]).dot(l) / l.length_squared()).clamp(0.0, 1.0); let e = q.distance(w[0] + l * t); if e < d { (d, s) = (e, run + t * l.length()) } run += l.length() }
    if d > 5.5 { return 0.0 } let end = smoothstep(0.0, 7.0, s) * smoothstep(0.0, 7.0, run - s); let cut = 1.9 * (1.0 - (d - 1.0).max(0.0) / 2.4); (if cut > 0.0 { -cut } else { 0.3 * (1.0 - ((d - 4.4) / 1.1).abs()).max(0.0) }) * end
}
/// The island the table below was measured on: the one the game plays. On any other seed the field stays level: no banks, no walls, no Drain.
const NAT_SEED: u64 = 1;
/// Ground as World shapes it without the lees, in 0.1 m on a 5 m lattice from (-735, 380): `probe`. Goes away as soon as Plan has a ground form of its own.
const NAT: [&str; 36] = [
        "7575757575757575757575757575757575757575757575757575757575757575757575757575757574",
    "6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f7073",
    "71717171717170707070706f6f6f70706f6f6f6f6f6f70707071717171717070707070707070717172",
    "7778787674726f6c6b6c6b6b6c6b6d6e6c6c6d6c6c6e6f707172737272717171717070706f70717071",
    "7f82817c76706a6561636464666567696969696a6b6c6d7071737373737271717171717171706f7070",
    "89898782786d645f5c5b5c5f606061636567676b6a6a6c6f71717171717171717171717171706e6f6f",
    "8f8e8b83776b615b5858585a5c5c5d5f6163666b6a6a6c6f70717171717171717171717171706f6e6e",
    "93918c8275675e585553545556585a5b5e61646a6a6a6c6e707171717171717171717171716f6e6d6d",
    "93918d8172635a55514f5051535457595a5d616567696a6d707171717171717373737271716f6d6c6a",
    "908f8b7f6f6157524d4b4d4f50525556575a5c606265666a6f7171717171717373737372706e6c6a68",
    "8d8c877b6d5f544e4a49494b4e5053555657595c5e6062656c6f70707171707273747372706d6a6867",
    "898883786a5d534c474545484a4d5153545557585a5b5d606467696b6d6e6e70717272716e6c696766",
    "85837f75685a504843414245474a4d50525355565758595b5e60646769696c6d6e6e6f6e6c6a696766",
    "7f7c786f63564b433e3c3f424446484b4d4f5253545555585a5d6062646568696a6b6c6c6a68686665",
    "797672695e51463d39393b3d40414245484a4c4e5051525456595b5e60616365666868696867666665",
    "726e6a62564a3f37333335373a3b3c3f42444547494b4d4d505357595c5e5f60626365666766666665",
    "6d67625a4f4238312d2e2f32343536383b3c3e3f42454646494c5053565a5b5d5f6062636465656565",
    "68615b52463b332c28292b2d2f303133343536383b3d3e3f4145494b4e5255595c5d5f606162626365",
    "655d54493d332d27242527292a2b2d2d2e2f3033353737383a3d414346484b51565a5c5d5e5f606163",
    "67554a3f342a25222020222325262828292b2d2f3233333435373a3c3d3e42494f54585a5b5d5e5f61",
    "685141362a211e1d1c1c1d1e1f2122232426292c2f2f2f2f3032333436373b41474c5154575a5b5d5e",
    "614a352b211a19191a1a1a1a1b1c1c1d1f2124272a2b2b2b2b2c2d2e303235393e43494d5156595a5c",
    "534c321e19161618191a1918181919191a1d2023252526262526282a2c2e3033363b41464b5055575a",
    "364426141314171a1b1b19181718171616191c1e1f202122212224262a2d2d2e3034393f454a515659",
    "2027110f10141a1d1f1f1b18171614121315181a1b1c1d1e1e1f2023272b2b2b2c2f353a40464c5256",
    "120d0d0d10171c2023211c181513110f1012141718191b1b1b1c1d1f232728282a2d31363b41474d52",
    "0a090b0c10181d2124221c1814110f0d0e0f1014161718191819191b1f232425272a2e32363c41474c",
    "0407090b0e151b1f23221c1814100d0c0c0c0e101213141516161617191c1e2023262a2d30353a3f45",
    "0004070a0c12181c21221e19150f0c0b0b0b0c0d0e0f101112121314151618191c202427292e33393f",
    "ffffffffffffffff0004080b0e13191e22201b150f0b0a09090a0a0b0d0e0f0f10101112131314161a1e2123272c3238",
    "fffffffffffffffd0001070a0c11161b20201b150e0b0908070708090b0b0b0c0d0e0e0f1010111314171b1e21252a2f",
    "fffffffffffffffcfffffffffffffffe0005080b0e14191d201c16100c0a0806050607090909090a0b0c0d0e0e0f10111214171a1e2225",
    "fffffffffffffffafffffffffffffffdffffffffffffffff0106090c11171b1f1c17120d0a0704010102050607070808090a0b0c0d0e0f0f101114181b1d",
    "fffffffffffffff8fffffffffffffffbfffffffffffffffd0002080a0d13191c1c18140e0a0702000000000002040505070808090b0b0c0d0e0f10131517",
    "fffffffffffffff6fffffffffffffff8fffffffffffffffbfffffffffffffffe0006090c1115191d1a160f0b080200fffffffffffffffffffffffffffffffefffffffffffffffeffffffffffffffffffffffffffffffff000000030506070809090b0c0d0e0f1112",
    "fffffffffffffff4fffffffffffffff7fffffffffffffffafffffffffffffffcffffffffffffffff03080b1014171d1b17100b080200fffffffffffffffefffffffffffffffdfffffffffffffffdfffffffffffffffdfffffffffffffffdfffffffffffffffdfffffffffffffffeffffffffffffffff0000010203050708090a0c0d0e0f",

];
const NAT_LO: Vec2 = vec2(-735., 380.);
fn natural(p: Vec2) -> f32 { let q = (p - NAT_LO) / 5.0; let (i, j) = (q.x.floor().clamp(0., 39.), q.y.floor().clamp(0., 34.)); let (u, v) = (saturate(q.x - i), saturate(q.y - j)); let at = |i: f32, j: f32| { let k = i as usize * 2; NAT[j as usize].get(k..k + 2).and_then(|s| u8::from_str_radix(s, 16).ok()).unwrap_or(0) as f32 * 0.1 };
    lerp(lerp(at(i, j), at(i + 1., j), u), lerp(at(i, j + 1.), at(i + 1., j + 1.), u), v) }
/// Until World offers a bank along a line: one tiny pad per metre of ground, each setting exactly one height.
fn stamp(p: &mut Plan) {
    let mut v = vec![]; for z in 394..555 { for x in -734..-536 { let q = vec2(x as f32, z as f32); let d: f32 = LEES.iter().map(|l| l.delta(q)).sum::<f32>() + drain(q); if d.abs() > 0.015 { v.push((x % 4 == 0 && z % 4 == 0, Pad { c: q, half: Vec2::splat(0.3), y: natural(q) + d, blend: 0.0 })) } } }
    v.sort_by_key(|a| a.0); p.pads.extend(v.into_iter().map(|a| a.1)); // the coarse 4 m lattice takes the last value it is given: its own
}
fn prop(p: &mut Plan, m: &str, at: Vec2, yaw: f32, y: Y, scale: f32, tint: u32) { let mesh = if m.contains('/') { m.to_string() } else { format!("plain/{m}") }; p.props.push(Prop { mesh, p: at, y, yaw, scale, tint: mesh::rgb(tint), r: 0.0 }) }
const PLAIN: u32 = 0xFFFFFF;
fn chest(p: &mut Plan, at: Vec2, yaw: f32) { p.loot.push(LootAt { p: at, kind: LootKind::Chest, yaw, y: None }) }
fn floor(p: &mut Plan, at: Vec2) { p.loot.push(LootAt { p: at, kind: LootKind::Floor, yaw: 0.0, y: None }) }
fn ammo(p: &mut Plan, at: Vec2, yaw: f32) { p.loot.push(LootAt { p: at, kind: LootKind::AmmoBox, yaw, y: None }) }
fn wall(p: &mut Plan, l: &Lee) {
    let h = l.half(); for (i, k) in l.panels.chars().enumerate() { prop(p, &format!("lee_{k}"), l.c + ACROSS * (-h + (i as f32 + 0.5) * 2.5), downwind(), Y::Span, 1.0, PLAIN) }
    // log ends, at the level of the wall they join; local +X looks against ACROSS
    for (side, m) in [(-1.0f32, "lee_end_b"), (1.0, "lee_end")] { prop(p, m, l.c + ACROSS * side * (h + 1.25), downwind(), Y::Abs(l.foot(side * h)), 1.0, PLAIN) }
}

// ---- flowers, laid out in lanes of one patch so that no edge is ever stepped ----
/// One lane of flowers along the wind from a0 (downwind end) to a1, 4 m wide. The outline is chosen so that Plan's 4 m patches fill it exactly.
fn lane(p: &mut Plan, a0: f32, a1: f32, b: f32, kind: Crop) {
    const W: f32 = 4.6; let k = 2.0 * WIND.x * WIND.y; let (mut l, mut best) = (((a1 - a0) / 4.0).round().max(1.0) * 4.0, 0.0f32); best += 0.1;
    for i in 1..16 { let t = l + i as f32 * 0.1; if (t * 0.5 + k * W * 0.5 + 0.12).rem_euclid(2.0) < 0.95 && (W * 0.5 + k * t * 0.5 + 0.12).rem_euclid(2.0) < 0.95 { best = i as f32 * 0.1; break } } l += best;
    let (c, u, v) = (at((a0 + a1) * 0.5, b), WIND * l * 0.5, ACROSS * W * 0.5); p.crops.push(CropField { poly: vec![c - u - v, c + u - v, c + u + v, c - u + v], kind, height: kind.full(), rows: along(), gaps: vec![] })
}
/// Single flowers where a lane gives out: dense at its end, then fewer and fewer over `reach` metres.
fn fray(p: &mut Plan, rng: &mut Rng, a: f32, dir: f32, b: f32, reach: f32, n: i32, tint: u32) { for _ in 0..n { let f = rng.f(); let q = at(a + dir * (0.6 + reach * f * f), b + rng.range(-2.3, 2.3) * (1.0 - 0.35 * f)); prop(p, "loose_flowers", q, rng.range(0.0, TAU), Y::Tilt, rng.range(0.8, 1.15), tint) } }
/// The wind's shadow behind a wall: lanes that grow shorter to the sides, a comet's tail.
fn shelter(p: &mut Plan, rng: &mut Rng, i: usize, kind: Crop, tint: u32, long: f32) { let l = &LEES[i]; let c = ab(l.c); let n = ((l.half() * 2.0) / 4.1).floor().max(1.0) as i32; for j in 0..n { let e = (j as f32 + 0.5) / n as f32 * 2.0 - 1.0; let b = c.y + (j as f32 - (n - 1) as f32 * 0.5) * 4.05; let len = ((long * (1.0 - 0.6 * e.abs()) + rng.range(-1.5, 1.5)) / 4.0).round().max(1.0) * 4.0; lane(p, c.x - 2.6 - len, c.x - 2.6, b, kind); fray(p, rng, c.x - 2.8 - len, -1.0, b, 5.0, 2, tint) } }

// ---- the grain of the ground ----
/// Paints tint and grass vertex by vertex: `f` gives a tint and a grass share for a point, or None. Runs of equal paint in one row become one `Look`.
fn paint(p: &mut Plan, lo: (i32, i32), hi: (i32, i32), f: impl Fn(Vec2) -> Option<([f32; 3], f32)>) {
    for z in lo.1..hi.1 { let mut run: Option<(i32, ([f32; 3], f32))> = None; for x in lo.0..=hi.0 { let c = if x < hi.0 { f(vec2(x as f32, z as f32)) } else { None }; if let Some((x0, k)) = run { if c != Some(k) { p.looks.push(Look { lo: vec2(x0 as f32, z as f32), hi: vec2(x as f32 - 1.0, z as f32), fade: 0.5, tint: k.0, grass: k.1 }); run = None } } if run.is_none() { run = c.map(|k| (x, k)) } } }
}
/// Mown stripes over the whole field, the pale landing strip, the rings.
fn grain(p: &mut Plan) {
    paint(p, (-850, 290), (-538, 556), |q| {
        let inside = |r: (Vec2, Vec2), m: f32| q.cmpgt(r.0 - m).all() && q.cmplt(r.1 + m).all(); if inside(BASE, 1.0) { return None } let c = ab(q);
        for i in RINGED { let l = LEES[i].local(q); let r = (l - vec2(-6.2, 0.0)).length(); if (r - 2.6).abs() < 0.8 { return Some(([1.62, 1.48, 1.12], 0.0)) } if r < 4.4 { return Some(([0.52, 0.70, 0.52], 0.75)) } }
        // the landing strip of the first years, 16 m wide
        if c.x > 91.0 && c.x < 284.0 && (c.y + 4.0).abs() < 8.0 { return Some((if (c.x / 24.0).floor() as i32 % 2 == 0 { [1.24, 1.16, 0.96] } else { [1.12, 1.10, 0.94] }, 0.10)) }
        // the field: swaths of uneven width, their ends run out at different lengths
        let w = c.y + 3.0 * (c.y * 0.071).sin(); let i = (w / 5.5).floor(); let h = |k| hash2(i as i32, k, 77); let (a0, a1) = (-58.0 + 26.0 * h(1), 122.0 + 44.0 * h(2)); if c.x < a0 || c.x > a1 || c.y < -66.0 || c.y > 92.0 || q.x < -734.0 || natural(q) < 2.6 + 0.8 * h(3) { return None } // never on sand
        Some(if (i as i32).rem_euclid(2) == 0 { ([1.30, 1.20, 0.90], 0.15) } else { ([0.72, 0.86, 0.76], 0.70) })
    })
}

/// Everything this region puts on the island: the old place until the new layout is switched over.
pub fn region(p: &mut Plan, seed: u64) { windsock(p, seed); approach(p) }
/// The new layout.
pub fn region_new(p: &mut Plan, seed: u64) { base(p, seed); approach(p); lounge(p); fair(p); lines(p); between(p); crest(p); arrival(p); wrecks(p); if TRAIL_ON { trail(p) } let known = seed == NAT_SEED; scales(p, known); windflower(p, WHEEL); kites(p, known); shore(p); if WATERSIDE_ON { waterside(p) } slope(p) }

/// Grass-roots airfield. Story: the Courier that never took off again. Landmark: the control tower. Runway east-west on the golden plateau.
fn windsock(p: &mut Plan, seed: u64) { use crate::places::{house, AMBER, CORAL, MINT, TEAL}; let mut s = Site::new(p, "Windsock Field", -660., 345., 12., 135., true, seed);
    s.pad(-5., 0., 125., 34., 30.); s.pad(-10., -38., 80., 22., 26.); s.pave(-125., 8., 118., 28., Cover::Asphalt); s.pave(-60., -30., 52., 8., Cover::Gravel); s.street(&[(118., -15.), (70., -15.), (70., 8.)], 3.4, Cover::Asphalt);
    s.bld(-52., -42., 2, Bld::new("industrial", Use::Warehouse, 4, 4, 2, Roof::Gable).front_gable().hall(1).tint(0xFFF0D8).roof_tint(0xE8A080)); s.bld(-26., -42., 2, Bld::new("industrial", Use::Garage, 4, 4, 2, Roof::Gable).front_gable().hall(1)); s.bld(6., -40., 2, Bld::new("modern", Use::Office, 3, 2, 4, Roof::Flat).roof_access().accent(CORAL)); s.bld(32., -42., 2, Bld::new("brick", Use::Inn, 5, 2, 1, Roof::Gable).accent(AMBER)); s.bld(-86., -44., 3, house(5).tint(MINT));
    s.put("gear/courier", -20., -10., E + 0.35, Y::Ground, 1.0, WHITE); s.stores(-34., -16.); s.stores(-4., -4.); s.tint("van", 14., -14., 0.7, mesh::rgb(AMBER)); s.tint("car_pickup", 24., -22., N, mesh::rgb(TEAL)); s.parking(44., -24., 3.2, 0., 6, N); s.row("barrel", -44., -23., 1., 0., 6, 0.);
    s.fence("fence_chain", 5., (-125., 33.), (118., 33.), &[40., 122., 200.]); s.put("radio_mast", 62., -44., 0., Y::Ground, 0.7, WHITE); s.prop("container_open", -78., -14., 0.3); s.loot(LootKind::Chest, -78., -14.6, 0.3); s.hull(100., -26., 0.4, 1.3, CORAL); s.prop("gas_pump", 40., -8., S); s.prop("gas_pump", 43., -8., S);
}

/// Fence, wire mesh with razor wire on top, 5 m panels from `a` to `b`, the outside to the left of the run; `gaps` = stretches (from, to) in metres along the run that stay open.
fn wire(p: &mut Plan, a: Vec2, b: Vec2, gaps: &[(f32, f32)]) {
    let d = b - a; let u = d.normalize_or(Vec2::X); let n = (d.length() / 5.0).round() as i32; let yaw = (-u.y).atan2(u.x); for i in 0..n { let s = (i as f32 + 0.5) * 5.0; if gaps.iter().any(|g| s > g.0 - 0.1 && s < g.1 + 0.1) { continue } prop(p, "fence", a + u * s, yaw, Y::Span, 1.0, PLAIN) }
}
/// Everything of the base that must keep its distance from the runway: x -792..-540, z 281..392.
const BASE: (Vec2, Vec2) = (vec2(-792., 281.), vec2(-540., 392.));
/// Ground level of the base and height of every house floor over it.
const FLOOR: f32 = 12.0;
/// The island's air base (docs/AVIATION.md 4): runway, apron, houses in one line behind it, a fence with five ways through, three ways along: behind the houses, over the apron, in the ditch.
fn base(p: &mut Plan, seed: u64) {
    const WHITE_K: [u8; 3] = [255; 3];
    let mut s = Site::new(p, "Windsock Field", -660., 345., 12., 135., true, seed); s.pad(-5., 0., 125., 34., 30.); s.pad(8., -38., 100., 22., 22.); s.pave(-125., 8., 118., 28., Cover::Asphalt); s.pave(-88., -30., 61., 8., Cover::Asphalt); s.pave(-81., -56., 101., -28.5, Cover::Gravel);
    s.put("gear/courier", -24., -12., E + 0.35, Y::Ground, 1.0, WHITE_K); prop(s.p, "mast", vec2(-598., 289.), 0.0, Y::Ground, 1.0, PLAIN); for x in [-613.0f32, -610.0] { prop(s.p, "clutter/gas_pump", vec2(x, 322.), PI, Y::Ground, 1.0, 0xA4AC8E) }
    // the ditch south of the runway, 0.8 m deep: the long way under cover; and the lookout's level place on the west crest
    s.pad_y(-5., 40., 124., 1.4, 3.5, 11.2); s.pad_y(-180., -15., 9.5, 9.5, 12., 18.4);
    for (x, z, r) in [(-765., 305., 24.), (-770., 330., 20.), (-740., 330., 18.), (-556., 325., 20.), (-575., 315., 18.), (-528., 331., 13.)] { p.clear.push((vec2(x, z), r)) }
    p.claim("plain", vec2(-790., 349.), vec2(-538., 377.), false); // no bushes at the edge of the runway
    p.paths.push(Road { pts: vec![vec2(-541., 330.), vec2(-590., 330.), vec2(-590., 353.)], half: 3.4, cover: Cover::Asphalt, pins: vec![], bridges: vec![], street: false, name: "Windsock Field".into() });
    let y = Y::Abs(FLOOR); for (m, x, z, w) in [("hangar", -727.0f32, 303.0f32, PI), ("workshop", -695., 303., PI), ("mess", -628., 303., PI), ("tower", -654., 305., PI), ("barracks", -590., 303., PI), ("armoury", -562., 301., FRAC_PI_2)] { prop(p, m, vec2(x, z), w, y, 1.0, PLAIN) } prop(p, "fuel_store", vec2(-757., 334.), 0.0, Y::Ground, 1.0, PLAIN); prop(p, "radar", vec2(-771., 303.), PI, Y::Ground, 1.0, PLAIN);
    for (x, z, w) in [(-783.0f32, 287.0f32, 0.0f32), (-553., 287., 0.0), (-776., 387.5, PI), (-549., 387.5, PI)] { prop(p, "watchtower", vec2(x, z), w, Y::Ground, 1.0, PLAIN) }
    // five ways through the wire: main gate, north gate, cut wire, a hole, south gate. Both ends of the runway are open
    wire(p, vec2(-792., 281.), vec2(-547., 281.), &[(115.0, 130.0)]); wire(p, vec2(-792., 341.), vec2(-792., 281.), &[(40.0, 50.0)]); wire(p, vec2(-792., 392.), vec2(-792., 382.), &[]); wire(p, vec2(-542., 392.), vec2(-792., 392.), &[(20.0, 55.0), (75.0, 90.0), (125.0, 130.0), (155.0, 165.0), (175.0, 180.0), (225.0, 230.0)]); wire(p, vec2(-547., 281.), vec2(-547., 341.), &[(40.0, 55.0)]); wire(p, vec2(-542., 382.), vec2(-542., 392.), &[]);
    // the gate: hut and boom across the road, beside it a way for people, behind it a chicane
    prop(p, "guard_post", vec2(-549., 324.3), -FRAC_PI_2, y, 1.0, PLAIN); prop(p, "blast_wall", vec2(-541.4, 339.0), 0.92, Y::Ground, 1.9, PLAIN); for (x, z) in [(-557.5f32, 328.0f32), (-557.5, 326.2), (-565.5, 332.0), (-565.5, 333.8)] { prop(p, "gate_block", vec2(x, z), FRAC_PI_2, Y::Ground, 1.0, PLAIN) }
    for (x, z, w) in [(-560.0f32, 320.5f32, -FRAC_PI_2), (-651., 317.5, PI), (-643., 337.2, 0.0), (-744., 390.4, PI), (-693.4, 390.4, PI), (-644., 390.4, PI), (-610., 390.4, PI)] { prop(p, "sandbags", vec2(x, z), w, Y::Ground, 1.0, PLAIN) }
    for (x, z, w) in [(-552.5f32, 335.0f32, -FRAC_PI_2), (-737., 337.2, 0.0)] { prop(p, "clutter/sandbags", vec2(x, z), w, Y::Ground, 1.0, PLAIN) } // at the gate and before the hangar
    for (x, z, w) in [(-551.5f32, 318.0f32, -FRAC_PI_2), (-576., 321.5, PI), (-611., 319., PI), (-664., 317.6, PI), (-712., 318., PI), (-742.5, 316., PI)] { prop(p, "flood_mast", vec2(x, z), w, Y::Ground, 1.0, PLAIN) }
    // planes: the game puts the flyable ones beside the runway (x -767 + 23 k, z 346 or 380), nose 45 degrees to the runway, so nothing fixed stands between z 338 and 388; what does not fly stands in `yard`
    prop(p, "camo_net", vec2(-750., 318.5), 0.1, Y::Ground, 1.0, PLAIN); prop(p, "clutter/car_pickup", vec2(-750., 318.5), 0.1, Y::Ground, 1.0, 0x8E9A7A); prop(p, "camo_net", vec2(-592., 318.), 0.0, Y::Ground, 1.0, PLAIN); prop(p, "clutter/car_pickup", vec2(-594., 318.), 0.0, Y::Ground, 1.0, 0x8E9A7A); prop(p, "clutter/car_pickup", vec2(-603., 318.), PI, Y::Tilt, 1.0, 0x8E9A7A);
    for i in 0..9 { for z in [352.3f32, 373.7] { prop(p, "runway_lamp", vec2(-783. + i as f32 * 29.9, z), 0.0, Y::Ground, 1.0, PLAIN) } } prop(p, "runway_lamp", vec2(-735.2, 311.8), 0.0, Y::Abs(FLOOR + 0.02), 1.0, PLAIN); prop(p, "clutter/bed", vec2(-736.4, 311.), 0.0, Y::Abs(FLOOR + 0.02), 1.0, PLAIN);
    // cover behind the houses: nobody sees from one end of the way to the other
    for (m, x, z, w, t) in [("container_open", -748.0f32, 289.0f32, 0.3f32, 0x8E9A7Au32), ("shipping_container", -709., 288.6, 1.4, 0x8E9A7A), ("crate_stack", -690., 289., 0.2, 0xA4AC8E), ("shipping_container", -672., 297., 0.1, 0x8E9A7A), ("crate_stack", -652., 292., 0.6, 0xA4AC8E), ("log_pile", -634., 291., 0.1, 0xA4AC8E), ("crate_stack", -611., 296., 1.2, 0xA4AC8E), ("dumpster", -603., 292.4, 0.0, 0x8E9A7A), ("shipping_container", -587., 288., 1.5, 0x8E9A7A), ("crate_stack", -569., 291., 0.3, 0xA4AC8E), ("crate_stack", -706.5, 312., 0.4, 0xA4AC8E), ("crate_stack", -611.5, 312., 0.8, 0xA4AC8E), ("crate_stack", -691., 336.6, 0.5, 0xA4AC8E), ("crate_stack", -738., 296., 0.3, 0xA4AC8E)] { prop(p, &format!("clutter/{m}"), vec2(x, z), w, Y::Ground, 1.0, t) }
    for (q, w, h) in [(vec2(-734.5, 294.6), PI, 0.05), (vec2(-716.2, 308.5), FRAC_PI_2, 3.5), (vec2(-620., 307.3), 0.0, 0.05), (vec2(-689.5, 293.7), PI, 0.05), (vec2(-592.4, 307.2), 0.0, 0.05), (vec2(-601., 306.9), 0.0, 3.23), (vec2(-653.4, 300.6), PI, 12.03), (vec2(-558.1, 297.2), FRAC_PI_2, 0.05)] { p.loot.push(LootAt { p: q, kind: LootKind::Chest, yaw: w, y: Some(FLOOR + h) }) } // the last one is the bonded locker's place
    for (q, w) in [(vec2(-748., 326.), 1.2), (vec2(-681.5, 299.), FRAC_PI_2), (vec2(-748.5, 336.4), 0.4)] { chest(p, q, w) } for q in [vec2(-733., 301.), vec2(-690., 310.), vec2(-628., 305.), vec2(-771., 303.), vec2(-564., 304.), vec2(-746., 385.), vec2(-673., 385.), vec2(-599., 385.), vec2(-709., 300.), vec2(-609., 300.), vec2(-722.6, 336.)] { floor(p, q) } for q in [vec2(-731., 309.), vec2(-566., 297.), vec2(-640., 319.)] { ammo(p, q, 0.4) }
}
/// The fair's street on the east half of the runway: two rows of booths, 13 m between the counters, the carousel in the middle; Cloth Hall, canvas hangar, caravans.
/// The wheel stands on the terrace south of the wire, on the line of the third cross lane: one sees it from the apron.
const WHEEL: Vec2 = vec2(-600., 417.);
/// The fair, all of it south of z 400: Cloth Hall, a short street of stalls, the carousel, the caravans' ring.
fn fair(p: &mut Plan) {
    let mut r = Rng::new(47); let r = &mut r; let y = 11.35; const LAV: u32 = 0xB9A6E8; const CRM: u32 = 0xF4EBD6;
    p.pads.push(Pad { c: vec2(-572., 409.), half: vec2(16., 7.), y: 11.3, blend: 6.0 });
    // Cloth Hall: where the sails and the balloon were sewn. Sheets hang across it, so nobody sees from door to door
    let c = vec2(-572., 408.); for i in 0..5 { prop(p, "canvas_bay", c + vec2(5.0 * (i as f32 - 2.0), 0.), FRAC_PI_2, Y::Abs(y), 1.0, if i % 2 == 0 { LAV } else { CRM }) }
    for (i, (x, z)) in [(-7.0f32, -2.6f32), (-7., 2.2), (-1.5, -3.4), (-1.5, 3.2), (5., 0.4)].into_iter().enumerate() { prop(p, "cloth_sheet", c + vec2(x, z), if i % 2 == 0 { FRAC_PI_2 } else { -FRAC_PI_2 }, Y::Abs(y), 1.0, [0x9C8AD2, 0xE2523C, 0xE8B64A, 0x9C8AD2][i % 4]) }
    chest(p, c + vec2(2., 5.8), PI); floor(p, c + vec2(-4., 0.)); ammo(p, c + vec2(7.6, -4.8), 0.0);
    // the street runs from the wheel to the caravans, south of the hall
    let tints = [0xB9A6E8u32, 0xE8735A, 0xE8B64A, 0x9FC9C2]; for (i, (x, z, yaw)) in [(-583.0f32, 419.4f32, PI), (-576.4, 419.8, PI), (-569.8, 419.4, PI), (-580., 428.4, 0.0), (-573., 428.8, 0.0), (-566., 428.2, 0.0)].into_iter().enumerate() {
        prop(p, if i % 3 == 1 { "clutter/market_stall" } else { "booth_rings" }, vec2(x, z), yaw + r.range(-0.05, 0.05), Y::Ground, 1.0, tints[i % 4]); if i % 3 == 0 { floor(p, vec2(x, z + if i < 3 { -1.9 } else { 1.9 })) } }
    for x in [-584.0f32, -573.] { prop(p, "pennants", vec2(x, 424.), FRAC_PI_2, Y::Span, 1.0, PLAIN) } prop(p, "clutter/bench", vec2(-562., 423.6), FRAC_PI_2, Y::Ground, 1.0, PLAIN);
    // the carousel; the locker stands behind the organ
    let c = vec2(-633., 409.5); let cy = 10.6; p.pads.push(Pad { c, half: vec2(6., 5.), y: cy, blend: 6.0 }); prop(p, "carousel_base", c, 0.0, Y::Abs(cy + 0.02), 1.0, PLAIN); prop(p, "carousel_ring", c, 0.13, Y::Abs(cy + 0.02), 1.0, PLAIN); p.loot.push(LootAt { p: c + vec2(-2.35, 0.0), kind: LootKind::Chest, yaw: FRAC_PI_2, y: Some(cy + 0.39) });
    // caravans stand in a ring round the fire with their doors inwards; one place is empty (it went down the slope: `shore`)
    let c = vec2(-539., 427.5); prop(p, "clutter/campfire", c, 0.0, Y::Ground, 1.0, PLAIN); for i in 0..6 { if i == 4 { continue } let a = 0.35 + i as f32 * TAU / 6.0; let d = vec2(a.sin(), a.cos()); prop(p, "caravan", c + d * 9.2, a, Y::Tilt, 1.0, [0x9C8AD2, 0xE8B64A, 0xE8735A, 0x9FC9C2, 0, 0xB9A6E8][i]); if i % 2 == 0 { floor(p, c + d * 5.4) } }
    for i in 0..4 { let a = 1.1 + i as f32 * 1.5; prop(p, "deck_chair", c + vec2(a.sin(), a.cos()) * 2.7, a, Y::Ground, 1.0, [0xE2523C, 0x9C8AD2, 0xE8B64A, 0x9C8AD2][i]) }
}
/// The apron at work, everything on z 338 and less, and what stands along the runway: aircraft pens, walls, a dead tug with its trolleys, and the crash with a stand number. Nobody on foot
/// has more than 60 m without cover on either side of the runway; the runway itself stays free.
fn lounge(p: &mut Plan) {
    const DULL: u32 = 0xA4AC8E;
    // three that do not fly: under its cover, with a wing off, and in the hangar with the engine out
    prop(p, "plane_tarp", vec2(-716., 329.), PI, Y::Ground, 1.0, PLAIN); prop(p, "plane_wing", vec2(-628., 330.), PI, Y::Ground, 1.0, PLAIN); prop(p, "plane_engine", vec2(-727., 299.6), PI, Y::Abs(FLOOR + 0.02), 1.0, PLAIN);
    // pens round the first two, open to the runway; walls between the pens and beyond the ends of the apron, all of them turned a little
    for (x, z, w) in [(-723.6f32, 330.5f32, FRAC_PI_2), (-708.4, 328.5, FRAC_PI_2), (-637.0, 329.5, FRAC_PI_2), (-619.4, 330.5, FRAC_PI_2), (-774., 335.6, 0.12), (-664.8, 337.2, 0.0), (-601., 336.6, -0.1), (-578., 337.0, 0.16), (-769.5, 391.8, FRAC_PI_2 + 0.05), (-719.5, 391.8, FRAC_PI_2 - 0.06), (-669.5, 391.8, FRAC_PI_2 + 0.04), (-757., 390.3, 0.05), (-706., 390.3, -0.08), (-655., 390.3, 0.1), (-556.6, 390.2, 0.1)] { prop(p, "blast_wall", vec2(x, z), w, Y::Ground, 1.0, PLAIN) }
    // the tug gave up on the way to the armoury; its train stands where it stopped, one trolley got further by hand
    prop(p, "tug", vec2(-677.6, 334.4), -1.36, Y::Ground, 1.0, PLAIN); for (x, z, w) in [(-681.9f32, 335.2f32, -1.42f32), (-686.1, 335.6, -1.55), (-660., 329.8, 0.5), (-606.5, 326.5, -0.9), (-571., 306.2, 0.2)] { prop(p, "trolley", vec2(x, z), w, Y::Ground, 1.0, PLAIN) }
    for (x, z, w) in [(-741.0f32, 328.0f32, 0.35f32), (-686.4, 326.6, -0.9), (-611.5, 331.6, 2.3)] { prop(p, "towbar", vec2(x, z), w, Y::Ground, 1.0, PLAIN) }
    // hydrants on z 334; only the hose itself, which nobody bumps into, reaches out to where the flyable machines stand
    for (x, z, d) in [(-742.5f32, 334.0f32, 0.35f32), (-669.6, 334.4, -0.3), (-613.0, 335.6, 0.12)] { let d = vec2(d, 1.0).normalize(); prop(p, "fuel_hose", vec2(x, z) + d * 5.0, (-d.y).atan2(d.x), Y::Ground, 1.0, PLAIN) }
    for (x, z, w) in [(-711.4f32, 334.6f32, 0.3f32), (-632.6, 335.6, -0.4), (-698., 317.6, 1.9)] { prop(p, "crew_set", vec2(x, z), w, Y::Ground, 1.0, PLAIN) }
    // it came in over the wheel, took the fence with it and stopped here. The crew painted a stand round it
    prop(p, "plane_crash", vec2(-573., 394.4), 0.5, Y::Tilt, 1.0, PLAIN); for (x, z, w, n) in [(-580.8f32, 394.6f32, FRAC_PI_2, 3), (-565.2, 394.6, FRAC_PI_2, 3), (-575.0, 401.6, 0.0, 3), (-571., 401.6, 0.0, 3)] { stroke(p, vec2(x, z), w, n, 0xF0AC2C) }
    let mut put = |m: &str, x: f32, z: f32, yaw: f32, k: f32, t: u32| prop(p, &format!("clutter/{m}"), vec2(x, z), yaw, Y::Ground, k, t);
    for i in 0..9 { let f = i as f32; if i % 3 == 1 { put("crate_stack", -654.6, 323.6 + f * 1.5, FRAC_PI_2, 1.0, DULL) } else { put("crate_wood", -654.6, 323.6 + f * 1.5, 0.0, 0.9, DULL) } }
    for x in [-648.6f32, -643.4] { for z in [322.6f32, 328.2, 333.6] { if z > 330.0 && x > -645.0 { continue } put("tent", x, z, 0.0, 1.0, 0x7F8A66) } }
    for (m, x, z, y) in [("crate_stack", -604.6f32, 334.6f32, 0.3f32), ("pallet", -703.6, 331.6, 0.4), ("crate_stack", -702.6, 335.6, 1.2), ("log_pile", -729.4, 336.4, 0.1), ("pallet", -690., 330.4, 0.1)] { put(m, x, z, y, 1.0, DULL) }
    chest(p, vec2(-651.6, 331.4), FRAC_PI_2); floor(p, vec2(-668., 330.)); floor(p, vec2(-646.0, 337.6)); floor(p, vec2(-699.6, 332.4)); floor(p, vec2(-576.6, 389.6)); ammo(p, vec2(-640.6, 326.4), 0.6);
}
/// One painted stroke, `n` lines of chalk side by side, from the middle `c` along `yaw`.
fn stroke(p: &mut Plan, c: Vec2, yaw: f32, n: i32, tint: u32) { let side = vec2(yaw.sin(), yaw.cos()); for k in 0..n { prop(p, "chalk_line", c + side * 0.16 * (k as f32 - (n - 1) as f32 * 0.5), yaw, Y::Up(0.012), 1.0, tint) } }
/// Digit 4 x 8 m on the ground, read by a pilot who flies along `up`; `c` = middle of its foot. Segments a to g as on a clock display.
fn digit(p: &mut Plan, c: Vec2, up: Vec2, segs: &str) {
    let right = vec2(-up.y, up.x); let (along, across) = if up.x.abs() > 0.5 { (0.0, FRAC_PI_2) } else { (FRAC_PI_2, 0.0) };
    for s in segs.chars() { let (r, u, yaw) = match s { 'a' => (0.0f32, 8.0f32, across), 'b' => (2.0, 6.0, along), 'c' => (2.0, 2.0, along), 'd' => (0.0, 0.0, across), 'e' => (-2.0, 2.0, along), 'f' => (-2.0, 6.0, along), _ => (0.0, 4.0, across) }; stroke(p, c + right * r + up * u, yaw, 4, 0xE8E2D0) }
}
/// Paint of runway and apron: edge lines, centre dashes, bars and numbers, the yellow taxi line, parking marks, tyre marks, and the oil. Flat and never solid: a plane rolls over it.
fn lines(p: &mut Plan) {
    let (white, yellow) = (0xE8E2D0, 0xF0AC2C); for z in [354.4f32, 371.6] { for i in 0..59 { stroke(p, vec2(-781.0 + i as f32 * 4.05, z), 0.0, 1, white) } } for i in 0..19 { stroke(p, vec2(-758.0 + i as f32 * 10.4, 363.0), 0.0, 3, white) }
    for x in [-780.0f32, -547.] { for i in 0..8 { stroke(p, vec2(x, 356.2 + i as f32 * 1.95), 0.0, 4, white) } } let (e, w) = (Vec2::X, -Vec2::X); digit(p, vec2(-775., 359.6), e, "abcdef"); digit(p, vec2(-775., 366.4), e, "abcdfg"); digit(p, vec2(-552., 366.4), w, "abged"); digit(p, vec2(-552., 359.6), w, "abc");
    for i in 0..9 { stroke(p, vec2(-727., 317. + i as f32 * 4.05), FRAC_PI_2, 2, yellow) } for i in 0..34 { stroke(p, vec2(-725. + i as f32 * 4.05, 351.0), 0.0, 2, yellow) }
    for (x, z) in [(-716.0f32, 331.0f32), (-747., 330.), (-628., 332.0), (-695., 331.)] { for i in 0..3 { stroke(p, vec2(x, z + 7.0 + i as f32 * 4.05), FRAC_PI_2, 2, yellow) } for sx in [-5.6f32, 5.6] { stroke(p, vec2(x + sx, z), FRAC_PI_2, 1, white) } stroke(p, vec2(x, z - 5.2), 0.0, 1, white); }
    for (x, q) in [(-747.0f32, "bc"), (-716., "abged"), (-695., "abgcd")] { digit(p, vec2(x + 4.4, 343.6), Vec2::Y, q) } // stands 1 to 3; the fourth is beside the runway, and it is taken
    for (x, n) in [(-733.5f32, 4), (-700.0, 3)] { for i in 0..n { stroke(p, vec2(x + i as f32 * 4.2, 316.6), 0.7, 2, yellow) } } // no parking before the gates
    // oil is a mesh, not ground paint: painted in steps of one metre it read as the shadow of something that is not there. It lies where machines stand: x, z, turn, size
    const OIL: [(f32, f32, f32, f32); 13] = [(-716.3, 327.2, 0.4, 1.3), (-714.6, 330.6, 2.1, 0.8), (-628.4, 328.0, 3.0, 1.4), (-626.9, 331.6, 5.1, 0.7), (-677.9, 332.6, 1.2, 1.1), (-683.8, 337.3, 4.4, 0.8), (-658.4, 331.4, 0.9, 0.9), (-747.2, 329.4, 5.6, 1.2), (-695.3, 330.2, 2.7, 1.3), (-693.9, 327.4, 3.8, 0.7), (-727.6, 318.6, 1.8, 1.0), (-695.6, 318.2, 0.2, 1.1), (-613.9, 334.0, 4.9, 0.8)];
    for (x, z, yaw, size) in OIL { prop(p, "oil_spot", vec2(x, z), yaw, Y::Up(0.004), size, PLAIN) }
    // the yard has the surface of the runway, only paler: gravel stays warm as sand whatever the tint (engine picture of 24 Dec 03:05). Joints and cracks are a mesh, apron_joints
    const GREY: [f32; 3] = [1.42, 1.42, 1.40]; let slab = |k: Option<([f32; 3], f32)>| k.map(|k| (std::array::from_fn(|i| k.0[i] * GREY[i]), k.1));
    paint(p, (-741, 289), (-559, 315), |q| { let c = (q / 9.0).floor(); let k = 0.94 + 0.1 * hash2(c.x as i32, c.y as i32, 13); Some(([k * 0.9, k * 0.96, k * 1.04], 0.0)) });
    for i in 0..4 { prop(p, "apron_joints", vec2(-729.375 + 37.25 * i as f32, 334.0), if i < 2 { 0.0 } else { PI }, Y::Up(0.004), 1.0, PLAIN) }
    paint(p, (-748, 315), (-599, 353), |q| slab({ let look = |q: Vec2| {
        // tyre marks: straight out of the hangar and the stands, and in wide curves onto the runway
        for x in [-727.0f32, -716., -628., -695., -747.] { if ((q.x - x).abs() - 1.4).abs() < 0.55 && q.y > 326.0 { return Some(([0.66, 0.65, 0.67], 0.0)) } } for (cx, r) in [(-704.0f32, 22.0f32), (-672., 22.), (-605., 22.), (-651., 22.)] { let d = q.distance(vec2(cx, 331.0)); if ((d - r).abs() - 1.4).abs() < 0.55 && q.y > 331.0 && q.x < cx { return Some(([0.84, 0.82, 0.80], 0.0)) } }
        let c = ((q - vec2(-748.0, 315.0)) / vec2(7.45, 7.6)).floor(); let n = hash2(c.x as i32, c.y as i32, 9); // one tone for each slab
        if n < 0.12 { return Some(([0.91, 0.91, 0.91], 0.0)) } Some((if n > 0.8 { [0.90, 0.90, 0.92] } else if n > 0.45 { [0.98, 0.98, 0.98] } else { [1.06, 1.05, 1.02] }, 0.0)) }; look(q) }));
    paint(p, (-784, 354), (-543, 373), |q| { // the forty-second: one wheel, all the way across
        const SKID: [Vec2; 7] = [vec2(-786., 349.), vec2(-770., 356.5), vec2(-735., 361.8), vec2(-690., 364.4), vec2(-655., 367.0), vec2(-636., 371.0), vec2(-622., 376.5)];
        // soft edges: the paint grid is coarser than a tyre is wide, a hard edge would show as steps from the air
        let off = SKID.windows(2).map(|w| { let (a, d) = (w[0], w[1] - w[0]); (a + d * saturate((q - a).dot(d) / d.length_squared())).distance(q) }).fold(f32::MAX, f32::min);
        let k = 0.42 * saturate((2.3 - off) / 1.9); if k > 0.06 { return Some(([1.0 - k, 1.0 - k, 1.0 - k * 0.93], 0.0)) }
        let far = (q.x + 755.0).abs().min((q.x + 572.0).abs()); let n = hash2(q.x as i32 / 9, q.y as i32, 3); if far < 21.0 && ((q.y - 361.5).abs() < 1.1 || (q.y - 364.6).abs() < 1.1) && n > 0.25 { return Some(([0.66, 0.66, 0.68], 0.0)) } if far < 14.0 && (q.y - 368.4).abs() < 0.8 && n > 0.5 { return Some(([0.76, 0.76, 0.78], 0.0)) }
        let c = (q / 11.0).floor(); if hash2(c.x as i32, c.y as i32, 7) > 0.74 { return Some(([1.10, 1.09, 1.06], 0.0)) } None })
}
/// No trees in the way of a plane: discs without trees along the runway and beyond both ends.
fn approach(p: &mut Plan) {
    let (lo, hi) = RUNWAY; let z = (lo.y + hi.y) * 0.5; let mut x = lo.x; while x <= hi.x { p.clear.push((vec2(x, z), 38.0)); x += 20.0 }
    for i in 0..9 { let d = 8.0 + i as f32 * 14.0; for x in [lo.x - d, hi.x + d] { p.clear.push((vec2(x, z), 25.0)) } }
}
/// What stands in the wind between the lees: every 20 to 30 m something to run to. Small windmills behind a windbreak, sheets left out to dry, tied-down crates.
fn between(p: &mut Plan) {
    let mut r = Rng::new(59); let t = [0x9C8AD2u32, 0xE2523C, 0xE8B64A, 0x9FC9C2];
    for (i, (a, b)) in [(25.5f32, 20.0f32), (-17., 21.), (41.5, -25.), (93., 9.), (-19., -23.), (27., 63.), (110., -14.), (-32., 58.)].into_iter().enumerate() { prop(p, "mills", at(a, b), upwind() + r.range(-0.15, 0.15), Y::Span, 1.0, t[i % 4]) }
    for (i, (a, b)) in [(-45.0f32, 5.0f32), (60., -6.), (49., 62.), (117., -8.), (-10., -28.), (53.5, 28.)].into_iter().enumerate() { prop(p, "cloth_sheet", at(a, b), upwind() + r.range(-0.2, 0.2), Y::Ground, 1.0, t[(i + 1) % 4]) }
    for (i, (a, b)) in [(-34.0f32, 18.0f32), (25., 50.), (113., 6.), (-22., 43.), (92., 42.), (14., -46.), (70., 30.)].into_iter().enumerate() { let q = at(a, b); prop(p, if i % 3 == 2 { "clutter/hay_round" } else { "clutter/crate_stack" }, q, r.range(0.0, TAU), Y::Ground, 1.0, PLAIN); prop(p, "clutter/barrel", q + vec2(1.9, 0.6), 0.0, Y::Ground, 1.0, PLAIN); if i % 2 == 0 { floor(p, q + WIND * 1.8) } }
}
/// A trodden way: bare earth, one lane wide, never quite straight.
fn trodden(p: &mut Plan, way: &[Vec2], half: f32) { p.paths.push(Road { pts: way.to_vec(), half, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "Windsock Field".into() }) }
/// The west crest: the wind-watcher's lookout, the highest seat of the region; a worn path climbs to it from the end of the runway.
fn crest(p: &mut Plan) {
    let c = vec2(-840., 330.); let l = |x: f32, z: f32| c + ACROSS * x - WIND * z; let y = 18.4; prop(p, "lookout", c, downwind(), Y::Abs(y), 1.0, PLAIN);
    trodden(p, &[vec2(-784., 364.), vec2(-797., 360.), vec2(-806., 349.), vec2(-820., 345.), vec2(-829., 337.), l(6.5, 7.5), l(4.25, 4.2)], 0.9);
    for x in [-1.1f32, 1.1] { prop(p, "deck_chair", l(x, 7.2), upwind(), Y::Ground, 1.0, if x < 0.0 { 0x9C8AD2 } else { 0xE2523C }) }
    p.loot.push(LootAt { p: l(1.2, -1.3), kind: LootKind::Chest, yaw: downwind(), y: Some(y + 6.42) }); p.loot.push(LootAt { p: l(1.0, -1.2), kind: LootKind::Floor, yaw: 0.0, y: Some(y + 0.05) }); ammo(p, l(-4.4, 3.0), 0.4);
    for (m, x, z) in [("crate_stack", -5.0f32, -1.4f32), ("barrel", -3.4, 4.8), ("log_pile", -0.6, -5.2)] { prop(p, &format!("clutter/{m}"), l(x, z), downwind(), Y::Ground, 1.0, PLAIN) }
}
/// From the farm road to the fair: one follows the trodden grass and the pennants. One waggon did not make it.
fn arrival(p: &mut Plan) {
    let way = [vec2(-488., 423.), vec2(-503., 416.), vec2(-519., 412.), vec2(-541., 412.5), vec2(-556., 416.5), vec2(-566., 424.), vec2(-584., 424.)]; trodden(p, &way, 1.25); let mut r = Rng::new(67); let r = &mut r;
    for i in 0..way.len() - 1 { let (a, b) = (way[i], way[i + 1]); let u = (b - a).normalize_or(Vec2::X); let n = vec2(-u.y, u.x) * if i % 2 == 0 { 3.3 } else { -3.3 }; if i != 3 { prop(p, "pennants", (a + b) * 0.5 + n, -u.y.atan2(u.x), Y::Span, 1.0, PLAIN) } for _ in 0..5 { let q = a.lerp(b, r.f()) + n * r.range(-1.2, 1.2); prop(p, "loose_flowers", q, r.range(0.0, TAU), Y::Tilt, r.range(0.8, 1.1), if r.chance(0.5) { 0xE2523C } else { 0x9C6AD8 }) } }
    let c = vec2(-516.5, 404.8); prop(p, "caravan_broken", c, 0.32, Y::Tilt, 1.0, 0xE8B64A); for (m, x, z, y, k) in [("crate_wood", -4.6f32, -2.6f32, 0.4f32, 0.6f32), ("crate_wood", -5.4, -1.2, 1.3, 0.5), ("chair", 3.6, -2.4, 2.2, 1.0), ("wheelbarrow_tipped", 4.6, 0.4, 0.8, 1.0), ("washing_line", 0.6, -5.2, 0.3, 1.0)] { prop(p, &format!("clutter/{m}"), c + vec2(x, z), y, Y::Ground, k, PLAIN) } floor(p, c + vec2(-3.4, 2.6)); ammo(p, c + vec2(3.8, 2.2), 1.0);
    // lavender and poppies come down to the road, windmills on sticks on either side of the way
    for (x, z, l, k) in [(-502.0f32, 432.0f32, 26.0f32, Crop::Lavender), (-505.0, 435.6, 34.0, Crop::Lavender), (-508.0, 439.2, 26.0, Crop::Lavender), (-497.0, 401.0, 18.0, Crop::Poppy), (-500.0, 397.4, 22.0, Crop::Poppy)] { let q = ab(vec2(x, z)); let t = if matches!(k, Crop::Poppy) { 0xE2523C } else { 0x9C6AD8 }; lane(p, q.x - l * 0.5, q.x + l * 0.5, q.y, k); fray(p, r, q.x - l * 0.5, -1.0, q.y, 5.0, 4, t) }
    for (x, z, w, t) in [(-526.0f32, 420.6f32, 0.2f32, 0x9C8AD2u32), (-527.6, 395.0, -0.3, 0xE2523C)] { prop(p, "mills", vec2(x, z), upwind() + w, Y::Span, 1.0, t) } prop(p, "clutter/finger_post", vec2(-491.5, 419.4), 0.7, Y::Ground, 1.0, PLAIN); prop(p, "clutter/bench", vec2(-508.6, 420.0), 0.3, Y::Ground, 1.0, PLAIN);
}
/// Off switch for the trail alone.
pub const TRAIL_ON: bool = true;
/// The forty-second landing, to be followed on foot from the west cliff to STAND 4: it came in with the wind instead of against it, lost a wheel at the edge, the pilot jumped, and it landed without him.
/// The crew has marked the way with yellow arrows. Beside the runway nothing solid stands between z 338 and 389.
fn trail(p: &mut Plan) {
    let to = |a: Vec2, b: Vec2| { let d = b - a; (-d.y).atan2(d.x) }; // turns a mesh's right side from a towards b
    let way = [vec2(-889., 280.), vec2(-876., 284.), vec2(-861., 288.), vec2(-842., 290.5), vec2(-822., 290.), vec2(-808., 292.), vec2(-799., 303.), vec2(-797., 320.), vec2(-792., 336.), vec2(-784., 347.)]; trodden(p, &way, 0.7); trodden(p, &[vec2(-626., 375.), vec2(-611., 380.5), vec2(-598., 386.), vec2(-586., 391.)], 0.7);
    for (c, r) in [(vec2(-884., 282.), 9.0f32), (vec2(-866., 284.), 13.), (vec2(-846., 290.), 13.), (vec2(-822., 288.), 14.), (vec2(-804., 290.), 14.)] { p.clear.push((c, r)) }
    let a = to(way[0], way[2]); prop(p, "lost_wheel", vec2(-887.6, 277.6), a, Y::Ground, 1.0, PLAIN); prop(p, "furrow", vec2(-878.4, 283.2), a, Y::Tilt, 1.0, PLAIN); prop(p, "furrow", vec2(-885.8, 283.8), to(vec2(-887.6, 277.6), vec2(-884.4, 288.8)), Y::Tilt, 0.75, PLAIN); trodden(p, &[vec2(-881.6, 282.4), vec2(-882.0, 287.0)], 0.6); prop(p, "lost_seat", vec2(-884.4, 288.8), FRAC_PI_2 + 0.25, Y::Tilt, 1.0, PLAIN);
    prop(p, "lost_chute", vec2(-866.4, 276.4), 0.5, Y::Ground, 1.0, PLAIN); prop(p, "lost_wing", vec2(-847.4, 293.4), to(way[2], way[3]) + 0.5, Y::Ground, 1.0, PLAIN); prop(p, "furrow", vec2(-835.6, 290.3), to(way[3], way[4]), Y::Tilt, 1.0, PLAIN); prop(p, "lost_door", vec2(-825.4, 286.8), 0.7, Y::Ground, 1.0, PLAIN);
    // scraps between the finds, and flowers where the ground was torn open
    for (i, (x, z)) in [(-886.4f32, 280.4f32), (-871.6, 280.6), (-863.0, 279.4), (-850.6, 288.4), (-840.2, 287.4), (-828.4, 290.8), (-819.6, 285.6), (-597.4, 388.8), (-584.6, 390.0)].into_iter().enumerate() { let q = vec2(x, z); prop(p, "lost_bits", q, i as f32 * 1.9, Y::Tilt, 0.85 + 0.1 * (i % 3) as f32, PLAIN); for n in 0..4 { let a = i as f32 + n as f32 * 1.7; prop(p, "loose_flowers", q + vec2(a.cos(), a.sin()) * (1.9 + 0.5 * (n % 3) as f32), a, Y::Tilt, 1.0, [0xE2523C, 0xE8B64A, 0xE9DDC3][(i + n) % 3]) } }
    // the last metres: through the fence to its stand
    prop(p, "furrow", vec2(-592.4, 391.4), to(way[0], vec2(-873., 287.6)), Y::Tilt, 1.0, PLAIN); prop(p, "lost_wing", vec2(-601.4, 390.6), 2.0, Y::Ground, 0.9, PLAIN); prop(p, "clutter/crate_wood", vec2(-588.6, 397.6), 0.6, Y::Ground, 0.8, 0xA4AC8E);
    for (x, z, tx, tz) in [(-882.4f32, 278.4f32, -861.0f32, 288.0f32), (-855.4, 285.0, -836., 290.), (-815.4, 294.4, -806., 293.), (-801.6, 312.4, -794., 334.), (-793.4, 334.4, -780., 350.), (-624., 390.4, -590., 392.)] { let q = vec2(x, z); prop(p, "found_sign", q, to(q, vec2(tx, tz)), Y::Ground, 1.0, PLAIN) }
    // the search party's camp in the hollow; its letters blow away faster than they are gathered
    for (m, x, z, y, t) in [("tent", -812.0f32, 280.4f32, PI - 0.5, 0x7F8A66u32), ("tent", -804.6, 279.6, PI + 0.4, 0x7F8A66), ("table", -808.6, 285.4, 0.2, PLAIN), ("chair", -808.0, 283.9, 0.3, PLAIN), ("campfire", -801.4, 285.6, 0.0, PLAIN), ("crate_stack", -815.4, 285.0, 0.4, 0xA4AC8E), ("hand_cart", -799.0, 290.6, 1.9, PLAIN), ("barrel", -802.0, 277.0, 0.0, 0xA4AC8E)] { prop(p, &format!("clutter/{m}"), vec2(x, z), y, Y::Ground, 1.0, t) }
    prop(p, "lost_mail", vec2(-811.6, 288.4), -0.5, Y::Tilt, 1.0, PLAIN); prop(p, "lost_mail", vec2(-917.0, 268.4), 0.9, Y::Tilt, 1.0, PLAIN); prop(p, "clutter/boat_small", vec2(-913.6, 262.0), 0.7, Y::Tilt, 1.0, PLAIN);
    // the shepherd's walls: one across the way with the hole the machine made, a fold on the slope to the sea, one on the hill in the north
    let mut wall = |x: f32, z: f32, w: f32| prop(p, "clutter/wall_stone", vec2(x, z), w, Y::Span, 1.0, PLAIN); // 1.25 m high, 5 m long: cover for a crouching man, and he can still jump it
    for (x, z, w) in [(-853.0f32, 297.6f32, 1.45f32), (-852.5, 302.5, 1.45), (-854.6, 281.0, 1.62), (-854.4, 276.1, 1.62), (-854.1, 271.3, 1.62), // across the hollow
        (-860.0, 429.0, 0.9), (-868.0, 318.0, 1.3), (-866.8, 322.9, 1.3), (-865.6, 327.7, 1.3), (-849.0, 393.0, 0.1), (-844.1, 392.6, 0.1), (-851.7, 395.7, FRAC_PI_2), (-841.4, 395.3, FRAC_PI_2), (-848.9, 398.6, -0.05), // west of the lookout, fold south of the approach
        (-812.0, 256.0, 0.5), (-807.5, 253.7, 0.45), (-822.6, 246.0, 1.3), (-821.4, 241.1, 1.3), (-790.0, 226.0, 0.1), (-785.1, 225.7, 0.1), (-782.3, 228.3, FRAC_PI_2), (-792.7, 228.5, FRAC_PI_2), (-866.0, 232.0, 1.1), (-863.7, 227.5, 1.1), (-770.0, 258.0, -0.3), (-765.1, 259.6, -0.3), (-838.0, 212.0, 0.1), (-833.1, 211.5, 0.1), (-876.0, 252.0, 1.0),
        (-798.0, 272.0, 0.3), (-803.0, 278.0, 1.5), (-774.0, 271.0, 1.4), (-744.0, 268.0, 0.2), (-739.3, 267.5, 0.0), (-717.0, 262.0, 1.4), (-692.0, 270.0, 0.1), (-674.0, 262.0, 1.5), (-648.0, 273.0, 0.05), (-630.0, 271.6, 1.5), (-606.0, 273.6, -0.1), (-584.0, 270.6, 1.4)] { wall(x, z, w) }
    for (m, x, z, y) in [("crate_stack", -783.0f32, 291.0f32, 0.3f32), ("farm_trailer", -776.0, 297.0, 1.2), ("hay_round", -787.4f32, 231.4f32, 0.4f32), ("hay_round", -845.4, 396.0, 1.1), ("hay_round", -826.0, 226.0, 0.2), ("hay_round", -823.4, 224.4, 1.4), ("log_pile", -872.0, 300.4, 0.4), ("hay_round", -769.0, 242.0, 0.9), ("wheelbarrow_loaded", -809.4, 258.4, 0.8), ("bench", -795.0, 262.6, 0.5), ("crate_stack", -752.0, 222.0, 0.3), ("log_pile", -753.0, 262.0, 1.0), ("root_clamp", -531.0, 482.0, 0.6), ("log_stack", -512.0, 462.0, 1.9), ("hay_round", -858.0, 249.0, 0.7), ("milestone", -776.0, 214.0, 0.5), ("hay_round", -826.6, 404.0, 0.6), ("log_pile", -862.0, 352.0 - 18.0, 0.2)] { prop(p, &format!("clutter/{m}"), vec2(x, z), y, Y::Ground, 1.0, PLAIN) }
    chest(p, vec2(-806.4, 281.6), 0.2); chest(p, vec2(-787.0, 227.8), PI); ammo(p, vec2(-846.8, 290.6), 0.9); for (x, z) in [(-881.4f32, 290.2f32), (-869.0, 279.0), (-826.6, 289.2), (-843.6, 397.6), (-915.0, 270.6), (-810.0, 259.2), (-768.0, 244.4), (-822.0, 227.4), (-798.6, 316.0)] { floor(p, vec2(x, z)) }
}
/// In the workshop stands one mailplane made of five.
fn wrecks(p: &mut Plan) { prop(p, "plane_five", vec2(-697., 301.5), PI, Y::Abs(12.02), 1.0, PLAIN) }
/// Kite Hill: six kites and a seventh reel whose line does not go up.
fn kites(p: &mut Plan, known: bool) {
    for i in 0..6 { prop(p, "kite", vec2(-731. + 1.6 * (i as f32 * 1.7).sin(), 466. + i as f32 * 7.0), downwind() + 0.06 * (i as f32 * 2.1).sin(), Y::Ground, 1.0, [0xE2523C, 0x9C8AD2, 0xE8B64A, 0xE9DDC3, 0x9C8AD2, 0xE2523C][i]) }
    let (c, y) = (vec2(-745., 474.), 12.1); p.pads.push(Pad { c: c + vec2(0., 1.5), half: vec2(6., 5.), y: y - 0.05, blend: 4.0 }); prop(p, "kite_store", c, PI, Y::Abs(y), 1.0, PLAIN); for (x, z) in [(1.9f32, -1.5f32), (0.2, -1.6)] { p.loot.push(LootAt { p: c + vec2(x, z), kind: LootKind::Chest, yaw: PI, y: Some(y + 0.03) }) } p.loot.push(LootAt { p: c + vec2(0.6, 0.9), kind: LootKind::AmmoBox, yaw: 0.4, y: Some(y + 0.03) });
    for (x, z) in [(-741.0f32, 425.0f32), (-748., 404.), (-746., 455.)] { floor(p, vec2(x, z)) } prop(p, "clutter/bench", vec2(-739.5, 415.), -FRAC_PI_2, Y::Ground, 1.0, PLAIN);
    // planks over the Drain where the landing strip and the hill path cross it
    for (a, b) in [(82.7f32, -4.0f32), (79.0, 46.0)] { if !known { break } let y = natural(at(a - 4.4, b)).max(natural(at(a + 4.4, b))) + 0.22; prop(p, "plank_bridge", at(a, b), along(), Y::Abs(y), 1.0, PLAIN) }
    for (x, z) in [(-850.0f32, 172.0f32), (-838., 238.), (-835., 278.), (-812., 402.)] { prop(p, "clutter/windpump", vec2(x, z), upwind(), Y::Ground, 1.0, PLAIN) } floor(p, vec2(-841., 300.)); floor(p, vec2(-834., 232.));
}
/// Lagoon: the caravan that got away, a bar to wade on, and the islet with the weather balloon.
fn shore(p: &mut Plan) {
    prop(p, "caravan", vec2(-606., 563.), 2.5, Y::Tilt, 1.0, 0xE2523C); floor(p, vec2(-615., 542.)); p.loot.push(LootAt { p: vec2(-606., 563.) + vec2(1.05, 0.1), kind: LootKind::Floor, yaw: 0.0, y: None });
    for i in 0..23 { let f = i as f32 / 22.0; let c = vec2(-654., 646.).lerp(vec2(-714., 741.), f) + vec2(5.0 * (f * 5.0).sin(), 0.0); p.pads.push(Pad { c, half: vec2(2.5, 2.5), y: lerp(-0.45, -0.6, (f * PI).sin()), blend: 5.0 }) }
    let c = vec2(-695., 771.); prop(p, "balloon", c, downwind(), Y::Ground, 1.0, PLAIN); chest(p, c + vec2(2.2, -2.4), 0.6); ammo(p, c + vec2(-3.0, 2.0), 0.0); for q in [vec2(-699., 764.), vec2(-712., 768.)] { floor(p, q) } prop(p, "clutter/crate_stack", c + vec2(1.5, 2.8), 0.4, Y::Ground, 1.0, PLAIN); prop(p, "clutter/barrel", c + vec2(-2.4, -2.6), 0.0, Y::Ground, 1.0, PLAIN);
}
/// Off switch for the water's side alone.
pub const WATERSIDE_ON: bool = true;
/// Between the Scales and the lagoon. Whoever comes up from the bar meets the field's water post first: a machine hauled out of the shallows, its wings off, under the field's second windsock.
/// Further along the shore what fishermen and farmers left, never more than 60 m apart, and at the eastern end the waggon of those who want to see the wheel but not hear the organ.
fn waterside(p: &mut Plan) {
    let to = |a: Vec2, b: Vec2| { let d = b - a; (-d.y).atan2(d.x) };
    // the water post, side-on to the bar and clear of the poppy bed behind it
    let c = vec2(-692., 523.); p.clear.push((c, 11.0)); prop(p, "plane_wing", c, 1.15, Y::Tilt, 1.0, PLAIN); prop(p, "windsock", vec2(-683.4, 532.6), downwind(), Y::Ground, 1.0, PLAIN); prop(p, "furrow", vec2(-704.6, 527.6), to(vec2(-709., 530.), c), Y::Tilt, 0.8, PLAIN); prop(p, "found_sign", vec2(-706.4, 511.0), to(vec2(-706.4, 511.0), vec2(-690., 460.)), Y::Ground, 1.0, PLAIN);
    trodden(p, &[vec2(-706., 533.), vec2(-703.4, 519.), vec2(-703., 503.), vec2(-694., 488.), vec2(-687., 466.)], 0.7);
    for (m, x, z, y, t) in [("tent", -678.6f32, 526.4f32, 2.6f32, 0x7F8A66u32), ("sandbags", -688.0, 538.4, 0.5, PLAIN), ("rope_coil_heavy", -700.6, 524.6, 0.3, PLAIN), ("crate_wood", -682.0, 523.4, 0.5, 0xA4AC8E), ("barrel", -686.4, 533.6, 0.0, 0xA4AC8E)] { prop(p, &format!("clutter/{m}"), vec2(x, z), y, Y::Ground, 1.0, t) }
    prop(p, "trolley", vec2(-700.0, 513.6), 0.8, Y::Ground, 1.0, PLAIN); chest(p, vec2(-676.2, 529.4), 1.1); floor(p, vec2(-699.0, 516.4)); ammo(p, vec2(-684.0, 526.6), 0.4);
    // along the shore, from the bar to the caravan and on to the greenhouses
    for (m, x, z, y, s) in [("boat_small", -652.0f32, 541.0f32, 0.9f32, 1.0f32), ("campfire", -655.6, 536.4, 0.0, 1.0), ("log_pile", -664.0, 552.0, 0.4, 1.0), ("stone_heap", -661.0, 567.0, 1.0, 1.0), ("milestone", -678.0, 552.0, 0.4, 1.0), ("windbreak", -632.0, 535.0, 0.6, 1.0), ("crate_stack", -583.0, 540.0, 0.5, 1.0), ("hand_cart", -580.4, 541.6, 1.6, 1.0),
        ("boat_small", -560.0, 551.0, 2.4, 1.0), ("stone_heap", -566.0, 523.0, 0.2, 1.0), ("log_stack", -545.0, 545.0, 1.2, 1.0), ("bench", -544.0, 563.0, 2.8, 1.0), ("milk_churns", -532.0, 556.0, 0.3, 1.0), ("bale_rounds", -540.0, 512.0, 0.9, 1.0), ("wheelbarrow_loaded", -551.4, 503.0, 1.9, 1.0), ("stone_heap", -500.0, 510.0, 2.0, 1.0), ("bale_rounds", -497.0, 474.0, 2.2, 1.0), ("milestone", -491.0, 497.0, 0.2, 1.0), ("hay_round", -485.6, 488.0, 0.8, 1.0), ("log_pile", -762.0, 436.0, 0.5, 1.0), ("stone_heap", -709.0, 460.0, 0.7, 1.0), ("barrel", -705.4, 559.0, 0.0, 1.0), ("rope_coil_heavy", -704.0, 560.4, 0.6, 1.0), ("buoy", -645.4, 575.6, 0.4, 1.0), ("bench", -740.6, 443.4, 1.9, 1.0)] { prop(p, &format!("clutter/{m}"), vec2(x, z), y, if m == "boat_small" || m == "buoy" { Y::Tilt } else { Y::Ground }, s, PLAIN) }
    for (x, z, w) in [(-641.0f32, 520.0f32, 0.35f32), (-712.0, 508.0, 1.1), (-619.0, 524.0, 1.3), (-590.0, 521.0, 0.2), (-556.0, 533.0, 1.0), (-551.2, 528.4, 1.0), (-524.0, 527.0, 0.3), (-519.2, 525.6, 0.3), (-509.0, 484.0, 1.4), (-487.0, 512.0, 1.5), (-496.0, 450.0, 0.2), (-538.0, 462.0, 1.3), (-485.0, 468.0, 1.4), (-778.0, 446.0, 1.2), (-777.0, 450.9, 1.4), (-760.0, 424.0, 1.2), (-782.0, 480.0, 1.3)] { prop(p, "clutter/wall_stone", vec2(x, z), w, Y::Span, 1.0, PLAIN) }
    floor(p, vec2(-650.6, 537.6)); floor(p, vec2(-558.0, 548.2)); floor(p, vec2(-541.0, 547.6)); chest(p, vec2(-563.4, 520.6), 2.0);
    // the quiet waggon
    let c = vec2(-520., 502.); prop(p, "caravan", c, 0.5, Y::Tilt, 1.0, 0x9C8AD2); for (m, x, z, y, t) in [("table", -4.2f32, 3.0f32, 0.3f32, PLAIN), ("chair", -5.4, 2.6, 1.2, PLAIN), ("chair", -3.4, 4.3, 3.4, PLAIN), ("washing_line", 5.6, 3.6, 1.1, PLAIN), ("crate_wood", 3.2, -2.8, 0.7, PLAIN)] { prop(p, &format!("clutter/{m}"), c + vec2(x, z), y, Y::Ground, 1.0, t) }
    prop(p, "mills", c + vec2(-7.0, -3.4), upwind(), Y::Span, 1.0, 0xE8B64A); chest(p, c + vec2(4.8, -1.6), 0.5); floor(p, c + vec2(-4.8, 5.2));
}
/// The Scales: open ground between the runway and the lagoon.
fn scales(p: &mut Plan, known: bool) {
    p.claim("plain", vec2(-735., 374.), vec2(-535., 540.), false); if known { stamp(p) } grain(p); if known { for l in &LEES { wall(p, l) } } let mut rng = Rng::new(41); let r = &mut rng; let (poppy, lav) = (0xE2523C, 0x9C6AD8);
    // the long beds: every lane starts and stops where it likes
    for (b, a0, a1, k, t) in [(-2.2f32, -13.0f32, 58.0f32, Crop::Poppy, poppy), (1.9, -19.0, 65.0, Crop::Poppy, poppy), (6.0, -9.0, 53.0, Crop::Poppy, poppy), (33.4, -26.0, 30.0, Crop::Lavender, lav), (37.5, -12.0, 71.0, Crop::Lavender, lav),
        (-33.0, -14.0, 11.0, Crop::Lavender, lav), (-37.1, -8.0, 8.0, Crop::Lavender, lav), (-45.0, -20.0, 14.0, Crop::Poppy, poppy), (-49.1, -28.0, 10.0, Crop::Poppy, poppy), (83.0, 20.0, 60.0, Crop::Poppy, poppy)] { lane(p, a0, a1, b, k); fray(p, r, a0, -1.0, b, 9.0, 9, t); fray(p, r, a1, 1.0, b, 6.0, 4, t) }
    for (i, k, long) in [(0usize, Crop::Lavender, 12.0f32), (3, Crop::Lavender, 13.), (5, Crop::Lavender, 15.), (9, Crop::Poppy, 14.), (12, Crop::Lavender, 11.), (13, Crop::Poppy, 13.), (15, Crop::Lavender, 10.)] { shelter(p, r, i, k, if k == Crop::Poppy { poppy } else { lav }, long) }
    // best seats: the longest lee of the first file is full of chairs, all with their backs to the wind
    let l = &LEES[1]; for row in 0..3 { for i in 0..7 { if r.chance(0.16) { continue } let q = l.c + WIND * (1.6 + row as f32 * 1.95 + r.range(-0.08, 0.08)) + ACROSS * (l.half() - 1.4 - i as f32 * 1.66 - 0.5 * (row % 2) as f32 + r.range(-0.07, 0.07)); let (w, t) = (downwind() + r.range(-0.12, 0.12), [0x9C8AD2, 0xE2523C, 0x9C8AD2, 0xE8B64A][r.below(4)]);
        if i < 6 { prop(p, "deck_chair", q, w, Y::Tilt, 1.0, t) } } } // a player is 0.76 m wide: between two chairs there is always more than that
    // chalk along the wind: beside the poppies, and both edges of the old landing strip
    for b in [-5.4f32, 9.2] { for i in 0..21 { prop(p, "chalk_line", at(62. - i as f32 * 4.05, b), along(), Y::Span, 1.0, PLAIN) } }
    for b in [-12.0f32, 4.0] { for i in 0..47 { let q = at(93. + i as f32 * 4.05, b); if q.y < BASE.1.y + 2.0 { continue } prop(p, "chalk_line", q, along(), Y::Span, 1.0, PLAIN) } }
    for (a, b, c) in [(68.0f32, -4.0f32, 0x9C8AD2u32), (112., 10., 0xE2523C), (52., 12.5, 0xE8B64A)] { prop(p, "kite", at(a, b), downwind() + 0.05 * (a * 0.7).sin(), Y::Ground, 1.0, c) }
    prop(p, "windsock", at(72., 5.), downwind(), Y::Ground, 1.0, PLAIN);
    for i in RINGED { let l = &LEES[i]; chest(p, l.c + WIND * 1.3 + ACROSS * (l.half() - 1.4) * if i == 1 { -1.0 } else { 1.0 }, downwind()) }
    for (i, b) in [(0usize, 3.0f32), (3, -2.0), (5, 6.0), (7, 0.0), (10, 1.0), (12, -2.0), (14, 0.0), (15, 2.0)] { let l = &LEES[i]; floor(p, l.c + WIND * 1.4 + ACROSS * b) } for (i, b) in [(4usize, 0.0f32), (9, -6.0), (16, 1.0)] { let l = &LEES[i]; ammo(p, l.c + WIND * 1.2 + ACROSS * b, downwind()) }
}
/// The fair wheel. Hub 20 m over its pad, 16 gondolas at 14.4 m, all turned square into the wind.
fn windflower(p: &mut Plan, c: Vec2) {
    let y = 11.3; p.pads.push(Pad { c, half: vec2(11., 10.), y, blend: 9.0 }); p.paves.push(Pave { lo: c - vec2(7., 6.), hi: c + vec2(7., 6.), cover: Cover::Gravel }); let (yaw, hub) = (upwind(), y + 20.0);
    prop(p, "windflower_frame", c, yaw, Y::Abs(y), 1.0, PLAIN); prop(p, "windflower_rotor", c, yaw, Y::Abs(hub), 1.0, PLAIN);
    let side = Quat::from_rotation_y(yaw) * Vec3::X; for i in 0..16 { let a = i as f32 * TAU / 16.0; let q = c + vec2(side.x, side.z) * a.sin() * 14.4; prop(p, "windflower_gondola", q, yaw, Y::Abs(hub + a.cos() * 14.4), 1.0, [0xE2523C, 0x9C8AD2, 0xE8B64A, 0x9C8AD2][i % 4]) }
}
/// Flower stripes on the slope north of the field, seen from the runway, the tower and the air.
fn slope(p: &mut Plan) { p.claim("plain", vec2(-676., 172.), vec2(-540., 279.), false); let c = ab(vec2(-608., 222.)); let mut r = Rng::new(43); for i in 0..5 { let k = if i % 2 == 0 { Crop::Lavender } else { Crop::Poppy }; for j in 0..3 { let b = c.y + (i as f32 - 2.0) * 16.0 + (j as f32 - 1.0) * 4.1; lane(p, c.x - 44.0 + r.range(-8.0, 8.0), c.x + 44.0 + r.range(-8.0, 8.0), b, k) } }
    // between the stripes: pieces of old field wall, and what the flower farmers left standing, so that nobody crosses the slope without cover
    for (i, a, what, w) in [(0usize, -30.0f32, "wall_stone", 0.0f32), (0, 8.0, "farm_trailer", 1.2), (0, 34.0, "wall_stone", 0.0), (1, -14.0, "stone_heap", 0.6), (1, 22.0, "wall_stone", 0.0), (2, -34.0, "bale_rounds", 1.4), (2, 4.0, "wall_stone", 0.0), (2, 38.0, "stone_heap", 2.4), (3, -18.0, "wall_stone", 0.0), (3, 20.0, "bale_rounds", 0.2)] {
        let q = |d: f32| at(c.x + a + d, c.y + (i as f32 - 1.5) * 16.0); let wall = what == "wall_stone"; prop(p, &format!("clutter/{what}"), q(0.0), along() + w, if wall { Y::Span } else { Y::Tilt }, 1.0, if what == "farm_trailer" { 0x9C8AD2 } else { PLAIN }); if wall { prop(p, "clutter/hay_round", q(9.0), 0.7 + a, Y::Ground, 1.0, PLAIN) }
    }
}

/// Harvest, surface and solidity of this region's own meshes (`plain/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    let i = |res, hp, y, surface, solid| Some(Info { harvest: Some(Harvest { res, hp, yield_: y }), surface, solid }); let fixed = |surface, solid| Some(Info { harvest: None, surface, solid }); use Resource::*;
    match name {
        "lee_b" => i(Brick, 320.0, 30, Surface::Rock, true), "lee_a" | "lee_end" | "lee_end_b" => i(Wood, 280.0, 30, Surface::Wood, true), "chalk_line" | "loose_flowers" | "runway_lamp" => fixed(Surface::Grass, false), "apron_joints" | "oil_spot" | "lost_bits" => fixed(Surface::Grass, false), "towbar" | "fuel_hose" => i(Metal, 90.0, 10, Surface::Metal, true),
        "canvas_bay" => i(Wood, 300.0, 24, Surface::Fabric, true), "cloth_sheet" => i(Wood, 60.0, 8, Surface::Fabric, true), "mills" => i(Wood, 70.0, 8, Surface::Fabric, true), "pennants" => i(Wood, 80.0, 8, Surface::Wood, true), "caravan" | "caravan_broken" => i(Wood, 340.0, 40, Surface::Wood, true), "lookout" => fixed(Surface::Wood, true), "booth_rings" => i(Wood, 180.0, 24, Surface::Wood, true), "plank_bridge" => i(Wood, 200.0, 20, Surface::Wood, true),
        "tower" => i(Brick, 2400.0, 60, Surface::Rock, true), "gate_block" => fixed(Surface::Rock, true), "barracks" | "mess" => i(Wood, 1400.0, 60, Surface::Wood, true), "guard_post" => i(Wood, 400.0, 30, Surface::Wood, true), "flood_mast" => i(Metal, 400.0, 30, Surface::Metal, true), "fence" => i(Metal, 100.0, 12, Surface::Metal, true), "mast" => i(Metal, 900.0, 60, Surface::Metal, true), "camo_net" => i(Wood, 160.0, 12, Surface::Fabric, true),
        "hangar" | "workshop" | "radar" => i(Metal, 1400.0, 60, Surface::Metal, true), "armoury" => i(Brick, 1400.0, 60, Surface::Rock, true), "fuel_store" => i(Metal, 900.0, 50, Surface::Metal, true), "watchtower" => i(Wood, 700.0, 50, Surface::Wood, true), "sandbags" => i(Wood, 300.0, 12, Surface::Fabric, true), "blast_wall" => i(Wood, 420.0, 20, Surface::Wood, true), "plane_tarp" | "plane_engine" | "plane_wing" | "plane_crash" => i(Metal, 420.0, 40, Surface::Metal, true), "lost_wheel" | "lost_door" | "lost_wing" | "lost_seat" => i(Metal, 200.0, 16, Surface::Metal, true), "lost_chute" => i(Wood, 260.0, 30, Surface::Wood, true), "lost_mail" => i(Wood, 90.0, 10, Surface::Fabric, true), "found_sign" => i(Wood, 60.0, 6, Surface::Wood, true), "furrow" => fixed(Surface::Grass, true), "tug" => i(Metal, 600.0, 40, Surface::Metal, true), "trolley" | "crew_set" => i(Metal, 240.0, 20, Surface::Metal, true),
        "plane_five" => i(Metal, 320.0, 36, Surface::Metal, true), "carousel_base" | "carousel_ring" => fixed(Surface::Wood, true), "kite_store" => fixed(Surface::Rock, true), "balloon" => fixed(Surface::Metal, true), "deck_chair" => i(Wood, 40.0, 6, Surface::Fabric, true), "kite" => i(Wood, 60.0, 8, Surface::Fabric, true), "windsock" => i(Metal, 140.0, 18, Surface::Metal, true), "windflower_frame" | "windflower_rotor" | "windflower_gondola" => fixed(Surface::Metal, true), _ => None }
}

// MOVERS (all of them are complete standing still)
// 1. plain/windflower_rotor + 16 x plain/windflower_gondola: hub at (-600, 31.3, 417), axis = WIND. Turns with the wind, 240 s a turn; gondolas keep upright at radius 14.4. Off/on: brake lever on the platform (y 14.4). People: gondolas carry; nothing pushes.
// 2. plain/carousel_ring: axis (-633, 409.5), 24 s a turn, looks the same every 60 degrees. States: stands / turns. Trigger: lever at the organ. People on the deck are carried; it waits while somebody stands half on, half off.
// 3. plain/windsock: at field (72, 5), swings +-4 degrees round its mast, never needs a trigger.
// 4. plain/balloon: static in version one.
#[cfg(test)]
mod tests {
    use super::*;
    /// Highest thing allowed beside the runway and for 120 m beyond its ends, metres above the ground it stands on.
    const LOW: f32 = 6.0;
    #[test]
    fn runway_is_clear() {
        let reg = crate::proxy::dev_registry(); let g = crate::generate_full(1, &reg); let w = &g.world; let (lo, hi) = RUNWAY; let h = |x: f32, z: f32| w.terrain.hf.height(x, z); let (mut on, mut tall) = (vec![], vec![]);
        for o in &w.objects {
            let a = reg.asset(o.mesh); let (mut b0, mut b1) = (Vec3::MAX, Vec3::MIN); for k in 0..8 { let c = vec3(if k & 1 == 0 { a.min.x } else { a.max.x }, if k & 2 == 0 { a.min.y } else { a.max.y }, if k & 4 == 0 { a.min.z } else { a.max.z }); let q = o.pos + o.rot * (c * o.scale); b0 = b0.min(q); b1 = b1.max(q) }
            let over = |l: Vec2, r: Vec2| b1.x > l.x && b0.x < r.x && b1.z > l.y && b0.z < r.y; let top = b1.y - h(o.pos.x, o.pos.z); let line = || format!("{} at ({:.0}, {:.0}), {top:.1} m", a.name, o.pos.x, o.pos.z);
            if over(lo, hi) && b1.y > 12.05 { on.push(line()) }
            if top > LOW && (over(vec2(lo.x, 333.), vec2(hi.x, 393.)) || over(vec2(lo.x - 120., 343.), vec2(lo.x, 383.)) || over(vec2(hi.x, 343.), vec2(hi.x + 120., 383.))) { tall.push(line()) }
        }
        let (mut y0, mut y1) = (f32::MAX, f32::MIN); for x in lo.x as i32..=hi.x as i32 { for z in lo.y as i32..=hi.y as i32 { let y = h(x as f32, z as f32); y0 = y0.min(y); y1 = y1.max(y) } }
        println!("runway {y0:.2}..{y1:.2} m, on it {}: {on:#?}\nover {LOW} m in the strips {}: {tall:#?}", on.len(), tall.len());
        assert!(on.is_empty(), "on the runway: {on:#?}"); assert!(y1 - y0 < 0.4, "runway not level: {y0}..{y1}"); assert!(tall.is_empty(), "too tall beside the runway: {tall:#?}");
    }
}
