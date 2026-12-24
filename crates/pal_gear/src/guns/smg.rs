//! LUMBRY "Porchlight": a switchgear maker's machine pistol. Level bakelite housing with one sloped rear corner, bolted onto a steel lower frame;
//! bare steel cooling slats standing in an open hand guard over a dark recess, heat-tinted towards the plain steel barrel, a flush amber charge window on the rear slope, a
//! butterscotch bakelite magazine lying along the left flank and standing just above the housing so that its rounds show, and a straight tube stock
//! with a clipped cloth-covered cable.
use super::*;
use pal_core::math::{fbm3, Rng};
use pal_core::mesh::{mix_rgb, mul_rgb, rgb};
use std::f32::consts::TAU;
const BORE: f32 = 0.078; const MUZZLE: f32 = 0.300; const UNDER: f32 = 0.0285; const HAND_F: f32 = 0.178; const SIGHT: f32 = 0.1400; const SIGHT_F: f32 = 0.030; const TOP: f32 = 0.112;
/// Ejection port face: x, y, f. Magazine: centre x, y, f and length, height, thickness.
const PORT: (f32, f32, f32) = (0.0362, 0.0890, 0.056); const MAG: (f32, f32, f32) = (-0.0480, 0.1010, 0.0560); const MAG_SZ: (f32, f32, f32) = (0.168, 0.046, 0.0250);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, UNDER, HAND_F), eject: g(PORT.0, PORT.1, PORT.2), mag: g(MAG.0, MAG.1, MAG.2), sight: g(0.0, SIGHT, SIGHT_F) };

/// Bakelite housing: (forward, centre y, half width, half height), rear to front. Level top, one straight slope down to the rear.
const BODY: [(f32, f32, f32, f32); 6] = [(-0.0950, 0.0685, 0.0270, 0.0215), (-0.0880, 0.0690, 0.0305, 0.0250), (-0.0320, 0.0768, 0.0330, 0.0344), (-0.0220, 0.0770, 0.0330, 0.0350), (0.0400, 0.0770, 0.0330, 0.0350), (0.1060, 0.0770, 0.0320, 0.0350)];
const E: f32 = 4.2;
/// Bakelite, upper and lower: deep plum (L* 30 and 22). Contrast comes from BARE, the bright worked steel of frame, slats, tube and barrel.
const SHELL: Pt = PLUM.hue(0x5F3D50); const LOW: Pt = PLUM_DK.hue(0x4C2C3F); const SCOTCH: Pt = pt(Mat::Plastic, 0xA9692F, 0.34); const CLOTH: Pt = pt(Mat::Fabric, 0xB7A488, 0.0); const BARE: Pt = pt(Mat::MetalBare, 0x6C767E, 0.4); const LAMP: Pt = pt(Mat::Emissive, 0xF56A00, 0.0).glow(30); const CREAM: Pt = pt(Mat::Plastic, 0xEADFC6, 0.3);

/// Repaint a finished part by position, unless `on` is false (bake version: one flat colour per part).
fn tone(on: bool, m: MeshData, f: impl Fn(Vec3, [u8; 3]) -> [u8; 3]) -> MeshData { if !on { return m } m.map(|v| { let c = f(v.p(), [v.col[0], v.col[1], v.col[2]]); v.col[..3].copy_from_slice(&c) }) }
/// Bakelite: polished pale along the upper edge, faint swirl in the moulding.
fn moulded(p: Vec3, c: [u8; 3]) -> [u8; 3] { let e = smoothstep(TOP - 0.020, TOP - 0.004, p.y) * smoothstep(0.016, 0.027, p.x.abs()); mul_rgb(mix_rgb(c, rgb(0x94707F), 0.55 * e), 1.0 + 0.14 * fbm3(p * 24.0, 3, 8)) }
/// Temper colours of steel that has been hot: straw, violet, blue with rising `t`.
fn heat(c: [u8; 3], t: f32) -> [u8; 3] { let t = saturate(t); let a = mix_rgb(c, rgb(0x6A4A26), smoothstep(0.10, 0.45, t) * 0.50); let b = mix_rgb(a, rgb(0x4C3458), smoothstep(0.45, 0.70, t) * 0.50); mix_rgb(b, rgb(0x2E4A72), smoothstep(0.72, 1.0, t) * 0.50) }
/// Rubbed-through sliver on the housing at ring angle `an` (0.785 = upper right edge), long axis forward: pale plum rim, bare metal inside.
fn scuff(a: &mut Asm, rng: &mut Rng, an: f32, f: f32, len: f32, wid: f32) {
    let k: Vec<f32> = (0..8).map(|_| rng.range(0.6, 1.25)).collect(); let i = (1..BODY.len() - 1).find(|&i| f <= BODY[i].0).unwrap_or(BODY.len() - 1); let (b0, b1) = (BODY[i - 1], BODY[i]);
    for (s, out, p) in [(1.0f32, 0.0007f32, SHELL.hue(0x86606F)), (0.70, 0.0012, pt(Mat::MetalPainted, 0xC3C6CC, 0.0))] { let mut m = MeshData::new(); let mut put = |u: f32, v: f32| { let f = f + u; let t = saturate((f - b0.0) / (b1.0 - b0.0)); let (sn, cs) = (an + v).sin_cos(); let q = |x: f32| x.signum() * x.abs().powf(2.0 / E); let n = vec3(cs, sn, 0.0); m.verts.push(Vertex::new(g((lerp(b0.2, b1.2, t) + out) * q(cs), lerp(b0.1, b1.1, t) + (lerp(b0.3, b1.3, t) + out) * q(sn), f), n, vec2(u, v * 0.03))) };
        put(0.0, 0.0); for i in 0..8 { let a = i as f32 / 8.0 * TAU; put(a.cos() * len * k[i] * s, a.sin() * wid * k[(i + 3) % 8] * s) } for i in 0..8u32 { m.idx.extend([0, 1 + (i + 1) % 8, 1 + i]) } a.add(m.pt(p)); }
}
/// Half width of the housing at a point of the side view.
fn flank(f: f32, y: f32) -> f32 { let i = (1..BODY.len() - 1).find(|&i| f <= BODY[i].0).unwrap_or(BODY.len() - 1); let (a, b) = (BODY[i - 1], BODY[i]); let t = saturate((f - a.0) / (b.0 - a.0)); lerp(a.2, b.2, t) * (1.0 - ((y - lerp(a.1, b.1, t)).abs() / lerp(a.3, b.3, t)).min(1.0).powf(E)).powf(1.0 / E) }
/// Eight-point pill, sheared by `sh` over its height.
fn pill(cx: f32, cy: f32, w: f32, h: f32, sh: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5, h * 0.5); let c = a.min(b) * 0.62; [(-a + c, -b), (a - c, -b), (a, -b + c), (a, b - c), (a - c, b), (-a + c, b), (-a, b - c), (-a, -b + c)].iter().map(|p| vec2(cx + p.0 + sh * p.1 / h, cy + p.1)).collect() }

pub fn build() -> Built { finish(asm(true)) }
/// The unfinished parts. `asm(false)` leaves out all painted wear (polish, scuffs, heat colours, cable stripe), for the bake.
pub fn asm(toned: bool) -> Asm {
    let mut a = Asm::default();
    housing(&mut a, toned); flanks(&mut a); guard(&mut a, toned); barrel(&mut a, toned); sights(&mut a); magazine(&mut a, toned); brace(&mut a, toned);
    handle(&mut a); trigger(&mut a, 0.024, 0.068, 0.0345, 0.034, STEEL_DK, CREAM);
    a
}
fn housing(a: &mut Asm, toned: bool) {
    let st: Vec<_> = BODY.iter().map(|b| (g(0.0, b.1, b.0), b.2, b.3)).collect(); a.add(tone(toned, grip(&st, Vec3::Y, E, 24).pt(SHELL), moulded));
    // steel lower frame: everything that takes load is bolted to it
    a.add(plate(&rnd(&[(-0.090, 0.058, 0.0), (-0.090, 0.046, 0.004), (-0.062, 0.0335, 0.008), (0.104, 0.0335, 0.004), (0.110, 0.040, 0.0), (0.110, 0.058, 0.0)], 2), &[], 0.0690, 0.0040).pt(BARE)); stakes(a, 0.0345, 0.0462, 0.0540, 0.0180, INK);
    if toned { let mut rng = Rng::new(31); for (an, f, len, wid) in [(0.80f32, 0.012f32, 0.0120, 0.055), (0.76, 0.074, 0.0085, 0.050), (0.79, -0.010, 0.0050, 0.040), (0.82, -0.0600, 0.0090, 0.060), (2.36, -0.0580, 0.0080, 0.055), (0.80, 0.092, 0.0050, 0.045)] { scuff(a, &mut rng, an, f, len, wid); } }
    // flush charge window on the rear slope, facing the shooter
    let tilt = |m: MeshData, d: f32| m.at(vec3(0.0, d, 0.0)).rx(0.298).go(0.0, 0.1028, -0.0605);
    a.add(tilt(deck(&rrect(0.0, 0.0, 0.0380, 0.0500, 0.0060, 2), &[rrect(0.0, 0.0, 0.0270, 0.0390, 0.0030, 1)], 0.0070, 0.0014), -0.0014).pt(STEEL_DK)); a.add(tilt(deck(&rrect(0.0, 0.0, 0.0280, 0.0400, 0.0, 1), &[], 0.0030, 0.0), -0.0004).pt(LAMP)); for i in 0..3 { a.add(tilt(block(0.0280, 0.0030, 0.0026, 0.0006).go(0.0, 0.0, -0.0098 + 0.0098 * i as f32), 0.0004).pt(STEEL_DK)); }
}
fn flanks(a: &mut Asm) {
    // ejection port with a steel bezel and a brass bolt
    let (x, y, f) = PORT; let w = flank(f, y);
    a.add(plate(&rrect(f, y, 0.060, 0.0240, 0.0050, 2), &[rrect(f, y, 0.049, 0.0140, 0.0030, 1)], 0.0080, 0.0012).go(x - 0.0034, 0.0, 0.0).pt(STEEL_DK)); a.add(plate(&rrect(f, y, 0.050, 0.0155, 0.0, 1), &[], 0.0016, 0.0).go(w + 0.0004, 0.0, 0.0).pt(VOID)); a.add(plate(&rrect(f - 0.006, y, 0.034, 0.0115, 0.0025, 1), &[], 0.0030, 0.0008).go(x - 0.0014, 0.0, 0.0).pt(DIAL));
    // rotary selector, the maker's switch
    let (kf, ky) = (-0.0020, 0.0800); let w = flank(kf, ky); a.add(turn(&[(0.0, -0.003), (0.0150, -0.003), (0.0150, 0.0012), (0.0, 0.0012)], 0.0008, 16).right().go(w, ky, kf).pt(STEEL_DK)); a.add(turn(&[(0.0, 0.0), (0.0118, 0.0), (0.0104, 0.0060), (0.0, 0.0060)], 0.0016, 14).right().go(w, ky, kf).pt(LOW)); a.add(plate(&pill(0.0, 0.0, 0.0205, 0.0060, 0.0), &[], 0.0050, 0.0012).rx(0.7).go(w + 0.0068, ky, kf).pt(CREAM));
    // rarity: a glass fuse in two zinc clips
    let (fy, ff) = (0.0790, -0.0470); let x = flank(ff, fy) + 0.0050; a.add(turn(&[(0.0, -0.0130), (0.0062, -0.0130), (0.0062, 0.0130), (0.0, 0.0130)], 0.0, 10).fwd().go(x, fy, ff).both().pt(TAG)); for s in [-1.0, 1.0] { a.add(turn(&[(0.0, -0.0036), (0.0070, -0.0036), (0.0070, 0.0036), (0.0, 0.0036)], 0.0010, 10).fwd().go(x, fy, ff + s * 0.0145).both().pt(DIAL)); a.add(block(0.0100, 0.0175, 0.0050, 0.0012).go(x - 0.0030, fy, ff + s * 0.0145).both().pt(ZINC)); }
    a.add(screws(0.0344, 0.0040, &[(0.0450, -0.066), (0.0450, 0.012), (0.0450, 0.096)]).pt(STEEL_LT));
    // cocking knob in a slot along the top
    a.add(deck(&pill(0.0, 0.1350, 0.0110, 0.0760, 0.0), &[], 0.0030, 0.0008).go(0.0, TOP, 0.0).pt(STEEL_DK)); a.add(deck(&pill(0.0, 0.1350, 0.0060, 0.0680, 0.0), &[], 0.0036, 0.0).go(0.0, TOP + 0.0001, 0.0).pt(VOID)); a.add(rod(0.0036, 0.0080, 0.0, 8).go(0.0, TOP - 0.002, 0.1540).pt(STEEL_LT)); a.add(turn(&[(0.0, 0.0), (0.0068, 0.0), (0.0084, 0.0050), (0.0070, 0.0085), (0.0, 0.0085)], 0.0014, 12).go(0.0, TOP + 0.0045, 0.1540).pt(STEEL));
}
/// Bakelite grip: one smooth swell, soft back strap, pill ribs, steel ferrule and a rounded foot.
fn handle(a: &mut Asm) {
    let v = vec3(0.0, 0.26, -1.0); let at = |t: f32, d: f32| g(0.0, 0.050 - 0.106 * t, 0.010 - 0.048 * t + d); let w = 0.0176;
    a.add(grip(&[(at(0.0, 0.0), w * 0.90, 0.0270), (at(0.18, 0.0), w * 0.94, 0.0240), (at(0.42, 0.0), w * 1.04, 0.0262), (at(0.66, 0.0), w * 1.04, 0.0258), (at(0.86, 0.0), w * 0.98, 0.0240), (at(0.98, 0.0), w * 1.0, 0.0245)], v, 2.7, 14).pt(LOW));
    a.add(grip(&[(at(0.12, -0.0110), w * 0.60, 0.0160), (at(0.42, -0.0110), w * 0.74, 0.0184), (at(0.68, -0.0110), w * 0.74, 0.0180), (at(0.88, -0.0110), w * 0.66, 0.0160)], v, 2.7, 10).pt(COAL));
    for i in 0..4 { let c = at(0.33 + 0.125 * i as f32, 0.004); a.add(plate(&pill(-c.z, c.y, 0.026 - 0.002 * i as f32, 0.0064, 0.003), &[], w * 2.08 + 0.0032, 0.0014).pt(COAL)); }
    a.add(grip(&[(at(0.965, 0.0), w * 1.10, 0.0268), (at(1.005, 0.0), w * 1.10, 0.0268)], v, 2.7, 14).pt(STEEL_DK)); a.add(grip(&[(at(1.02, 0.0), w * 1.06, 0.0260), (at(1.07, 0.0), w * 1.00, 0.0245)], v, 2.7, 14).pt(COAL));
}
/// Hand guard: bakelite rails above and below, dark cooling slats standing free over a deep recess, square steel front plate.
fn guard(a: &mut Asm, toned: bool) {
    a.add(block(0.0300, 0.0460, 0.1100, 0.002).go(0.0, 0.0770, 0.160).pt(VOID)); for i in 0..7 { let f = 0.1200 + 0.0148 * i as f32; a.add(tone(toned, block(0.0610, 0.0340, 0.0060, 0.0014).go(0.0, 0.0775, f).pt(BARE), |_, c| heat(c, (f - 0.158) / 0.060))); }
    let rail = |f0: f32, f1: f32, y: f32, w: f32, h: f32| grip(&[(g(0.0, y, f0), w, h), (g(0.0, y, f1), w, h)], Vec3::Y, 4.0, 18);
    a.add(tone(toned, rail(0.1000, 0.2160, TOP - 0.0120, 0.0300, 0.0120).pt(SHELL), moulded)); a.add(rail(0.1050, 0.2160, UNDER + 0.0185, 0.0310, 0.0185).pt(LOW));
    a.add(plate(&rnd(&[(0.2130, UNDER + 0.001, 0.0), (0.2220, UNDER + 0.001, 0.003), (0.2290, 0.0420, 0.003), (0.2290, 0.1040, 0.003), (0.2220, TOP + 0.0005, 0.003), (0.2130, TOP + 0.0005, 0.0)], 1), &[], 0.0620, 0.0050).pt(BARE));
    for i in 0..5 { a.add(plate(&pill(0.1300 + 0.0180 * i as f32, 0.0450, 0.0080, 0.0170, 0.004), &[], 0.0640, 0.0014).pt(COAL)); }
}
/// Plain steel barrel with temper colours, locking ring, drilled collar with a real bore.
fn barrel(a: &mut Asm, toned: bool) {
    a.add(tone(toned, turn(&[(0.0, 0.0), (0.0132, 0.0), (0.0132, 0.0200), (0.0132, 0.0350), (0.0132, 0.0480), (0.0, 0.0480)], 0.0, 14).fwd().go(0.0, BORE, 0.2260).pt(BARE), |p, c| heat(c, (-p.z - 0.224) / 0.046)));
    a.add(hoop(0.0100, 0.0190, 0.0080, 0.0018, 14).fwd().go(0.0, BORE, 0.2320).pt(STEEL)); a.add(hoop(0.0100, 0.0158, 0.0050, 0.0012, 14).fwd().go(0.0, BORE, 0.2540).pt(STEEL));
    let l = 0.0310; a.add(turn(&[(0.0, 0.0), (0.0170, 0.0), (0.0170, l), (0.0085, l), (0.0085, 0.004), (0.0, 0.004)], 0.0018, 16).fwd().go(0.0, BORE, MUZZLE - l).pt(STEEL)); a.add(rod(0.0084, 0.0010, 0.0, 10).fwd().go(0.0, BORE, MUZZLE - 0.0150).pt(VOID));
    for f in [0.0100, 0.0190] { a.add(plate(&rrect(MUZZLE - f, BORE, 0.0050, 0.0130, 0.0, 1), &[], 0.0346, 0.0).pt(VOID)); }
}
/// Ring sight on a steel saddle, front blade between two ears.
fn sights(a: &mut Asm) {
    let (y, f) = (SIGHT, SIGHT_F); a.add(plate(&rnd(&[(f - 0.024, TOP - 0.003, 0.0), (f + 0.024, TOP - 0.003, 0.0), (f + 0.018, TOP + 0.0050, 0.002), (f + 0.011, TOP + 0.0130, 0.0), (f - 0.011, TOP + 0.0130, 0.0), (f - 0.018, TOP + 0.0050, 0.002)], 1), &[], 0.0220, 0.0022).pt(STEEL_DK));
    a.add(hoop(0.0132, 0.0180, 0.0240, 0.0020, 16).fwd().go(0.0, y, f).pt(COAL)); a.add(hoop(0.0130, 0.0190, 0.0050, 0.0014, 16).fwd().go(0.0, y, f - 0.0125).pt(ZINC)); a.add(rod(0.0135, 0.0020, 0.0, 16).fwd().go(0.0, y, f - 0.0010).pt(LENS)); a.add(rod(0.0013, 0.0008, 0.0, 6).fwd().go(0.0, y, f - 0.0019).pt(CORAL.glow(110)));
    let f = 0.2040; a.add(block(0.0260, 0.0070, 0.0240, 0.0020).go(0.0, TOP + 0.0015, f).pt(STEEL_DK)); a.add(plate(&pts(&[(f - 0.0070, TOP), (f + 0.0050, TOP), (f + 0.0030, y - 0.001), (f - 0.0010, y - 0.001)]), &[], 0.0036, 0.0008).pt(CREAM));
    for s in [-1.0, 1.0] { a.add(plate(&pts(&[(f - 0.0100, TOP), (f + 0.0100, TOP), (f + 0.0060, y - 0.004), (f - 0.0040, y - 0.004)]), &[], 0.0036, 0.0010).go(s * 0.0105, 0.0, 0.0).pt(STEEL_DK)); }
}
/// Butterscotch box along the left flank, standing 12 mm above the housing. The top is open between two lips and shows the rounds.
fn magazine(a: &mut Asm, toned: bool) {
    let (x, y, f) = MAG; let (l, h, t) = MAG_SZ; let (r, e) = (f - l * 0.5, f + l * 0.5); let top = y + h * 0.5;
    let glow = |p: Vec3, c: [u8; 3]| mul_rgb(mix_rgb(c, rgb(0xCB8F48), 0.6 * smoothstep(top - 0.030, top, p.y)), 1.0 + 0.16 * fbm3(p * 28.0, 3, 14));
    a.add(tone(toned, plate(&rnd(&[(r, y - h * 0.5, 0.004), (e - 0.004, y - h * 0.5, 0.010), (e, top - 0.004, 0.010), (r, top - 0.004, 0.0)], 2), &[], t, 0.0040).go(x, 0.0, 0.0).pt(SCOTCH), glow));
    for s in [-1.0, 1.0] { a.add(tone(toned, block(0.0060, 0.0090, l - 0.034, 0.0016).go(x + s * (t * 0.5 - 0.0030), top - 0.0038, f - 0.002).pt(SCOTCH), glow)); } a.add(block(t - 0.010, 0.0020, l - 0.040, 0.0).go(x, top - 0.0036, f - 0.002).pt(VOID));
    // rounds lying across the box, noses outwards
    for i in 0..11 { a.add(turn(&[(0.0, -0.0066), (0.0046, -0.0066), (0.0046, 0.0066), (0.0, 0.0066)], 0.0, 7).right().go(x, top - 0.0036, r + 0.0290 + 0.0112 * i as f32).pt(DIAL)); }
    // steel cradle straps, catch and end cap; raised ribs on the outer face
    for (sf, w) in [(r + 0.0170, 0.0120), (e - 0.0220, 0.0100)] { a.add(plate(&rrect(sf, y, w, h + 0.0050, 0.003, 1), &[], t + 0.0044, 0.0020).go(x, 0.0, 0.0).pt(STEEL)); a.add(block(0.0180, h * 0.50, w * 0.9, 0.003).go(x + 0.0150, y - 0.0060, sf).pt(STEEL)); }
    a.add(plate(&rrect(r - 0.0010, y - 0.001, 0.0110, h * 0.80, 0.0035, 2), &[], t * 0.86, 0.0030).go(x, 0.0, 0.0).pt(CREAM)); for i in 0..5 { a.add(plate(&pill(r + 0.0420 + 0.0200 * i as f32, y - 0.0050, 0.0080, 0.0210, 0.005), &[], 0.0024, 0.0008).go(x - t * 0.5, 0.0, 0.0).pt(SCOTCH.hue(0x7C4A20))); }
}
/// Straight tube stock: steel tube, bakelite cheek sleeve, upright rubber-faced plate, cloth-covered cable clipped to the sleeve.
fn brace(a: &mut Asm, toned: bool) {
    let y = 0.0760; a.add(rod(0.0105, 0.105, 0.0, 12).fwd().go(0.0, y, -0.188).pt(BARE)); a.add(slab(&ngon(0.0, 0.0, 0.0195, 6, 0.0), &[], 0.0130, 0.0024).go(0.0, y, -0.1050).pt(STEEL_DK)); a.add(turn(&[(0.0, 0.0), (0.0160, 0.0), (0.0160, 0.0480), (0.0, 0.0480)], 0.0040, 14).fwd().go(0.0, y, -0.1640).pt(SHELL));
    const PY: f32 = 0.0560; let st = |f: f32, w: f32, h: f32| (g(0.0, PY, f), w, h); a.add(grip(&[st(-0.1740, 0.0180, 0.0400), st(-0.1860, 0.0210, 0.0470)], Vec3::Y, 3.6, 18).pt(LOW)); a.add(grip(&[st(-0.1880, 0.0230, 0.0500), st(-0.1960, 0.0230, 0.0500)], Vec3::Y, 3.6, 18).pt(RUBBER));
    for i in 0..5 { a.add(block(0.0330, 0.0085, 0.0070, 0.0020).go(0.0, PY - 0.0320 + 0.0160 * i as f32, -0.2030).pt(COAL)); }
    // cloth cable: brass ends, two steel clips
    let path = [g(0.0300, 0.0610, -0.0800), g(0.0305, 0.0600, -0.0960), g(0.0265, 0.0580, -0.1120), g(0.0185, 0.0600, -0.1300), g(0.0165, 0.0600, -0.1480), g(0.0110, 0.0520, -0.1660), g(0.0060, 0.0480, -0.1800)]; let c = spline(&path, 4); a.add(tone(toned, pal_core::mesh::tube(&c, &[0.0056], 8).pt(CLOTH), |p, c| if ((-p.z * 330.0 + p.y * 160.0).floor() as i32).rem_euclid(3) == 0 { mix_rgb(c, rgb(0x5E3B50), 0.75) } else { c }));
    let end = |m: MeshData| m.fwd(); a.add(end(turn(&[(0.0, 0.0), (0.0072, 0.0), (0.0086, 0.0040), (0.0086, 0.0150), (0.0, 0.0150)], 0.0010, 10)).go(0.0303, 0.0606, -0.0980).pt(DIAL)); a.add(end(turn(&[(0.0, 0.0), (0.0084, 0.0), (0.0084, 0.0090), (0.0070, 0.0120), (0.0, 0.0120)], 0.0010, 10)).go(0.0070, 0.0484, -0.1800).pt(DIAL));
    for (cx, cy, f) in [(0.0172, 0.0604, -0.1400), (0.0135, 0.0555, -0.1590)] { a.add(turn(&[(0.0, -0.0032), (0.0074, -0.0032), (0.0074, 0.0032), (0.0, 0.0032)], 0.0010, 10).fwd().go(cx, cy, f).pt(STEEL)); a.add(block(0.0080, 0.0130, 0.0056, 0.0012).go(cx - 0.0040, cy + 0.0080, f).pt(STEEL)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The bake reads one paint per part: without tone, both guns must come apart into a short list of paints, and painted decals must be gone.
    #[test]
    fn bake_version_has_flat_paints() {
        for (n, f) in [("smg", asm as fn(bool) -> Asm)] {
            let paints = |t: bool| paint_parts(f(t)).iter().map(|p| format!("{:?} {:06x} {}", p.mat, p.col, p.mesh.tris())).collect::<Vec<_>>();
            let (on, off) = (paints(true), paints(false)); println!("{n}: {} paints toned, {} plain: {off:#?}", on.len(), off.len());
            assert!(off.len() <= 20 && off.len() < on.len()); assert!(f(false).0.tris() < f(true).0.tris());
        }
    }
}
