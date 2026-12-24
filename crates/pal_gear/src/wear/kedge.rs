//! KEDGE: harvesting tool made from a small folding ship's anchor, held by the shank with the crown up. Our own design. The arms are hinged in the crown
//! and fold down along the shank once the lock collar is slid away; the short stock slides through its boss; the shackle at the foot takes the line.
//! Same grip, sweep, height and reach as gear/pickaxe, so the swing fits unchanged: the broad fluke (mesh +Z) strikes, the narrow bill trails.
//! Field words: f = forward (-Z), y up from the palm.
use super::*;
use pal_core::math::hash2; use pal_core::mesh::{mix_rgb, rgb, sphere, tube}; use std::f32::consts::PI;

/// Crown centre above the palm, foot of the shank, reach of bill (forward) and fluke (backward).
const HEAD: f32 = 0.432; const FOOT: f32 = -0.222; const BILL: f32 = 0.340; const FLUKE: f32 = 0.306;
/// Hinge pins of the arms.
const PIN: f32 = 0.0400; const PIN_Y: f32 = HEAD + 0.0080;
/// Turn of the fluke arm from the crown to the tip.
const BOW: f32 = 1.32;
pub const S: Sockets = Sockets { muzzle: g(0.0, 0.2330, -FLUKE), left_hand: g(0.0, -0.15, sweep(-0.15)), eject: g(0.0, HEAD, 0.0), mag: g(0.0, HEAD, 0.0), sight: g(0.0, HEAD + 0.078, 0.0) };

/// Paints, one per part, so that an outfit can swap the arms without touching the rest.
#[derive(Clone, Copy)]
pub struct Paints { pub arms: Pt, pub crown: Pt, pub shank: Pt, pub fittings: Pt, pub cord: Pt, pub steel: Pt, pub dark: Pt }
/// Red lead arms, slate shank, cream cord and stock ends.
pub const PLAIN: Paints = Paints { arms: pt(Mat::MetalPainted, 0x984126, 0.20), crown: pt(Mat::GunMetal, 0x3E4654, 0.24), shank: pt(Mat::MetalPainted, 0x404751, 0.20), fittings: pt(Mat::MetalPainted, 0xE3DAC2, 0.16), cord: pt(Mat::Fabric, 0x7D7152, 0.0), steel: pt(Mat::MetalBare, 0x6F7375, 0.16), dark: pt(Mat::Rubber, 0x23262B, 0.0) };
/// Davit's: crane orange arms.
pub const CRANE: Paints = Paints { arms: pt(Mat::MetalPainted, 0xC25C1D, 0.20), ..PLAIN };

pub fn build() -> Built { finish(asm(&PLAIN)) }
pub fn build_crane() -> Built { finish(asm(&CRANE)) }
/// Own LOD chain: the simplifier's error and the smallest part kept are tuned for this tool (see the test).
pub fn lods(p: &Paints) -> Vec<(MeshData, f32)> {
    let m = finish(asm(p)).0; let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let (d0, d1, d2) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0), (r * 160.0).clamp(60.0, 1600.0));
    let (l1, l2) = (reduce(&finish(level(p, 1)).0, LOD1.0, LOD1.1), reduce(&finish(level(p, 2)).0, LOD2.0, LOD2.1)); vec![(m, d0), (l1, d1), (l2, d2)]
}
const LOD1: (f32, f32) = (0.0140, 0.0016); const LOD2: (f32, f32) = (0.0300, 0.0030);
pub fn asm(p: &Paints) -> Asm { level(p, 0) }
/// `far` 0: everything. 1: coarser cord, no knot, rivets, beads. 2: smooth cord, no flanges, rim or marks. Thin parts would fall together and flicker in the simplifier.
fn level(p: &Paints, far: u8) -> Asm { let mut a = Asm::default(); shank(&mut a, p, far); crown(&mut a, p); arm(&mut a, p, true, far); arm(&mut a, p, false, far); a }

/// Forward sweep of the shank, the same as the pickaxe's haft: straight through the palm and the crown, kicked forward at the foot.
const fn sweep(y: f32) -> f32 { if y < -0.055 { let d = y + 0.055; 0.95 * d * d } else { 0.0 } }
/// Solid along the shank: (y, half width x, half depth z).
fn along(st: &[(f32, f32, f32)], n: u32, angle: f32) -> MeshData { skin(&st.iter().map(|s| ring(g(0.0, s.0, sweep(s.0)), Vec3::X * s.1, Vec3::NEG_Z * s.2, 2.0, n)).collect::<Vec<_>>(), angle) }
/// Round tube with cord grip, collars, stock boss and stock, lock collar, foot cap with shackle.
fn shank(a: &mut Asm, p: &Paints, far: u8) {
    a.add(along(&[(HEAD - 0.0300, 0.0170, 0.0190), (0.1000, 0.0170, 0.0190), (-0.0550, 0.0175, 0.0200), (-0.1000, 0.0180, 0.0205), (-0.1500, 0.0185, 0.0212), (-0.1900, 0.0195, 0.0225), (FOOT, 0.0205, 0.0235)], 18, 40.0).pt(p.shank));
    // cord grip between two collars, wound by hand: turns differ a little in height and thickness; darker where the palm sits; one loose end from a knot
    let (y0, y1, n) = (0.0850f32, -0.1520f32, if far == 0 { 20 } else { 10 }); let k = (y1 - y0) / n as f32; let mut st = vec![]; for i in 0..n { let (h, w) = (hash2(i, 3, 7) - 0.5, hash2(i, 9, 7) - 0.5); for (t, r) in [(0.04 + h * 0.10, 0.0), (0.28 + h * 0.16, 0.0030 + w * 0.0016), (0.72 + h * 0.16, 0.0030 + w * 0.0016), (0.96, 0.0)] { let y = y0 + k * (i as f32 + t); st.push((y, 0.0205 + r, 0.0235 + r)) } }
    if far == 2 { st = vec![(y0, 0.0225, 0.0255), (-0.0600, 0.0225, 0.0255), (-0.1100, 0.0225, 0.0255), (y1, 0.0225, 0.0255)] } let mut c = along(&st, if far == 0 { 14 } else { 10 }, 60.0).pt(p.cord); for v in &mut c.verts { let q = 1.0 - 0.34 * (-(v.pos[1] / 0.055).powi(2)).exp(); for k in 0..3 { v.col[k] = (v.col[k] as f32 * (q - 0.05 * k as f32 * (1.0 - q))) as u8 } } a.add(c);
    if far == 0 { let o = g(0.0262, 0.0740, 0.0060); a.add(sphere(0.0062, 10).at(o).pt(p.cord)); a.add(cable(&[o, o + g(0.0050, -0.0140, 0.0030), o + g(0.0010, -0.0300, 0.0090), o + g(0.0025, -0.0520, 0.0070)], 0.0024, 6).pt(p.cord)); a.add(cable(&[o, o + g(0.0040, -0.0080, -0.0050), o + g(0.0015, -0.0200, -0.0090)], 0.0024, 6).pt(p.cord)); }
    // welded sleeve at the upper end with a bead at both rims; depth marks of our own painted below it, broad and narrow ones
    a.add(along(&[(0.2640, 0.0190, 0.0210), (0.2620, 0.0205, 0.0225), (0.2060, 0.0205, 0.0225), (0.2040, 0.0190, 0.0210)], 18, 40.0).pt(p.crown)); for y in if far == 0 { vec![0.2650, 0.2030] } else { vec![] } { a.add(tube(&(0..=18).map(|i| { let t = i as f32 / 18.0 * PI * 2.0; g(0.0185 * t.cos(), y + 0.0008 * (t * 5.0).sin(), 0.0205 * t.sin()) }).collect::<Vec<_>>(), &(0..=18).map(|i| if i % 2 == 0 { 0.0027 } else { 0.0020 }).collect::<Vec<_>>(), 4).pt(p.steel)); }
    if far < 2 { for (y, h) in [(0.1860, 0.0052), (0.1660, 0.0022), (0.1460, 0.0022), (0.1260, 0.0052)] { a.add(along(&[(y + h * 0.5, 0.0174, 0.0194), (y - h * 0.5, 0.0174, 0.0194)], 14, 40.0).pt(p.dark)); } }
    for y in [0.0920, -0.1590] { a.add(along(&[(y + 0.0085, 0.0222, 0.0252), (y + 0.0070, 0.0240, 0.0270), (y - 0.0070, 0.0240, 0.0270), (y - 0.0085, 0.0222, 0.0252)], 20, 40.0).pt(p.crown)); }
    // stock: short bar through a boss, a ball at each end, keeper pin beside the boss
    a.add(along(&[(0.3280, 0.0200, 0.0220), (0.3240, 0.0245, 0.0265), (0.2860, 0.0245, 0.0265), (0.2820, 0.0200, 0.0220)], 20, 40.0).pt(p.shank));
    a.add(rod(0.0074, 0.1200, 0.0, 14).right().go(-0.0600, 0.3050, 0.0).pt(p.crown)); a.add(turn(&[(0.0080, 0.0), (0.0115, 0.0030), (0.0115, 0.0120), (0.0070, 0.0170), (0.0, 0.0185)], 0.0, 14).right().go(0.0545, 0.3050, 0.0).both().pt(p.fittings));
    // lock collar under the crown with its thumb lug on the right
    a.add(along(&[(0.3760, 0.0230, 0.0250), (0.3735, 0.0262, 0.0282), (0.3480, 0.0262, 0.0282), (0.3455, 0.0230, 0.0250)], 20, 40.0).pt(p.steel)); a.add(block(0.0110, 0.0150, 0.0200, 0.0025).go(0.0300, 0.3608, 0.0).pt(p.crown));
    // foot cap and shackle
    let c = sweep(FOOT) + 0.0020; a.add(along(&[(FOOT + 0.0300, 0.0225, 0.0258), (FOOT + 0.0270, 0.0250, 0.0285), (FOOT - 0.0040, 0.0250, 0.0285), (FOOT - 0.0090, 0.0200, 0.0235)], 20, 40.0).pt(p.crown)); a.add(plate(&rnd(&[(c - 0.0120, FOOT - 0.0220, 0.0080), (c + 0.0120, FOOT - 0.0220, 0.0080), (c + 0.0140, FOOT - 0.0050, 0.0), (c - 0.0140, FOOT - 0.0050, 0.0)], 3), &[], 0.0120, 0.0020).pt(p.crown));
    a.add(cable(&[g(0.0130, FOOT - 0.0130, c), g(0.0135, FOOT - 0.0300, c), g(0.0090, FOOT - 0.0460, c), g(0.0, FOOT - 0.0520, c), g(-0.0090, FOOT - 0.0460, c), g(-0.0135, FOOT - 0.0300, c), g(-0.0130, FOOT - 0.0130, c)], 0.0042, 10).pt(p.steel)); a.add(rod(0.0066, 0.0420, 0.0012, 12).right().go(-0.0210, FOOT - 0.0130, c).pt(p.steel));
}
/// Crown: solid block round the shank between two cheek plates that carry the hinge pins; lug with the lifting ring on top.
fn crown(a: &mut Asm, p: &Paints) {
    a.add(plate(&rnd(&[(-0.0240, HEAD - 0.0560, 0.004), (0.0240, HEAD - 0.0560, 0.004), (0.0300, HEAD - 0.0270, 0.004), (0.0090, HEAD - 0.0120, 0.006), (0.0075, HEAD + 0.0420, 0.003), (-0.0075, HEAD + 0.0420, 0.003), (-0.0090, HEAD - 0.0120, 0.006), (-0.0300, HEAD - 0.0270, 0.004)], 2), &[], 0.0420, 0.0020).pt(p.crown));
    let cheek = rnd(&[(-0.0300, HEAD - 0.0480, 0.012), (0.0300, HEAD - 0.0480, 0.012), (0.0660, HEAD - 0.0080, 0.018), (0.0640, HEAD + 0.0330, 0.018), (0.0, HEAD + 0.0420, 0.030), (-0.0640, HEAD + 0.0330, 0.018), (-0.0660, HEAD - 0.0080, 0.018)], 4); a.add(plate(&cheek, &[], 0.0090, 0.0022).go(0.0255, 0.0, 0.0).both().pt(p.crown));
    // hinge pins: washer in the gap, plain head on the right; on the left a slotted nut with a split pin through it
    for f in [PIN, -PIN] { a.add(turn(&[(0.0, 0.0), (0.0135, 0.0), (0.0135, 0.0040), (0.0095, 0.0070), (0.0, 0.0070)], 0.0008, 16).right().go(0.0298, PIN_Y, f).pt(p.steel)); a.add(rod(0.0150, 0.0420, 0.0, 14).right().go(-0.0210, PIN_Y, f).pt(p.steel));
        a.add(plate(&ngon(f, PIN_Y, 0.0150, 6, 0.5), &[], 0.0080, 0.0012).go(-0.0338, 0.0, 0.0).pt(p.steel)); a.add(rod(0.0082, 0.0145, 0.0010, 12).right().go(-0.0445, PIN_Y, f).pt(p.steel));
        a.add(cable(&[g(-0.0415, PIN_Y - 0.0140, f + 0.0040), g(-0.0415, PIN_Y - 0.0090, f), g(-0.0415, PIN_Y + 0.0090, f), g(-0.0415, PIN_Y + 0.0130, f - 0.0030), g(-0.0415, PIN_Y + 0.0150, f + 0.0010), g(-0.0415, PIN_Y + 0.0100, f + 0.0022)], 0.0015, 5).pt(p.dark)); }
    a.add(rod(0.0070, 0.0050, 0.0010, 6).right().go(0.0298, HEAD - 0.0330, 0.0).both().pt(p.steel));
    a.add(plate(&rnd(&[(-0.0150, HEAD + 0.0380, 0.0), (0.0150, HEAD + 0.0380, 0.0), (0.0110, HEAD + 0.0520, 0.0090), (-0.0110, HEAD + 0.0520, 0.0090)], 4), &[], 0.0140, 0.0024).pt(p.crown)); a.add(hoop(0.0150, 0.0240, 0.0092, 0.0036, 24).rz(PI * 0.5).go(0.0, HEAD + 0.0680, 0.0).pt(p.steel));
}
/// Forged section, half widths 1: flat inside, a parting edge from the dies along each flank, a ridge on the outside.
const FORGED: [(f32, f32); 14] = [(0.60, -1.0), (0.92, -0.64), (0.96, -0.08), (1.09, 0.10), (0.96, 0.28), (0.36, 0.82), (0.14, 0.99), (-0.14, 0.99), (-0.36, 0.82), (-0.96, 0.28), (-1.09, 0.10), (-0.96, -0.08), (-0.92, -0.64), (-0.60, -1.0)];
/// One arm, drawn forwards and turned half round for the fluke side: hinge eye, forged arm that thins outwards, then the broad riveted fluke with a
/// ground steel rim, or the narrow bill that hooks inwards.
fn arm(a: &mut Asm, p: &Paints, fluke: bool, far: u8) {
    const N: usize = 48; let reach = if fluke { FLUKE } else { BILL }; let flip = |m: MeshData| if fluke { m.ry(PI) } else { m };
    // middle line from its running angle (0 = level, a quarter turn = straight down), scaled to the reach
    let ang = |u: f32| if fluke { BOW * u } else { 1.18 * u + 0.62 * u.powi(6) }; let mut q = vec![Vec2::ZERO]; for i in 0..N { let t = ang((i as f32 + 0.5) / N as f32); let l = q[i]; q.push(l + vec2(t.cos(), -t.sin())); } let k = (reach - PIN) / q.iter().fold(1.0f32, |m, v| m.max(v.x));
    let on = |u: f32, o: f32| { let x = (u * N as f32).clamp(0.0, N as f32 - 0.001); let i = x as usize; let c = q[i].lerp(q[i + 1], x - i as f32) * k; let (s, t) = ang(u).sin_cos(); g(0.0, PIN_Y + c.y + o * t, PIN + c.x + o * s) };
    let heavy = if fluke { 1.10 } else { 0.90 }; let half = |u: f32| { let e = smoothstep(0.86, 1.0, u); (lerp(lerp(0.0165, 0.0125, u) * heavy, 0.0100, e), lerp(lerp(0.0300, 0.0135, u.powf(0.8)) * heavy, 0.0045, e)) };
    a.add(flip(rod(0.0290, 0.0340, 0.0022, 24).right().go(-0.0170, PIN_Y, PIN).pt(p.arms)));
    let rings: Vec<Vec<Vec3>> = (0..=13).map(|i| { let u = if i < 12 { i as f32 / 12.6 } else { [0.965, 1.0][i - 12] }; let (w, d) = half(u); FORGED.iter().map(|f| on(u, f.1 * d) + Vec3::X * (f.0 * w)).collect() }).collect();
    // paint rubbed through along the ridge: grey primer first, steel where it hits most
    let mut m = skin(&rings, 28.0).pt(p.arms); let base = rgb(p.arms.col); for v in &mut m.verts { let c = v.p(); let (u, _) = (0..=60).map(|i| i as f32 / 60.0).map(|u| (u, on(u, 0.0).truncate().distance(c.truncate()) + (on(u, 0.0).z - c.z).abs())).fold((0.0, 9.0f32), |b, x| if x.1 < b.1 { x } else { b });
        let n = on(u, 1.0) - on(u, 0.0); if (c - on(u, 0.0)).dot(n) > half(u).1 * 0.93 { let t = smoothstep(0.30, 0.90, u + 0.35 * (hash2((u * 25.0) as i32, 5, 3) - 0.5)); let to = if t > 0.45 { rgb(p.steel.col) } else { [0x7C, 0x78, 0x74] }; v.col[..3].copy_from_slice(&mix_rgb(base, to, t * 0.9)[..3]); } } a.add(flip(m));
    // palm: thick spade on the inner side, its rear edge standing off the arm, a web between them
    let (t0, t1) = if fluke { (0.49, 1.005) } else { (0.68, 1.0) }; let (off, w) = if fluke { (0.0720, 0.0730) } else { (0.0440, 0.0290) }; let (b, e) = (on(t0, -off), on(t1, -0.0020)); let l = b.distance(e); let d = (e - b) / l; let turn_x = d.y.atan2(-d.z); let th = 0.0100; let place = |m: MeshData| m.rx(turn_x).at(b);
    let spade = rnd(&[(-0.0110, l), (-w, l * 0.36), (-w * 0.80, 0.0), (w * 0.80, 0.0), (w, l * 0.36), (0.0110, l)].map(|q| (q.0, q.1, if q.1 == l { 0.004 } else { 0.012 })), 3); a.add(flip(place(deck(&spade, &[], th, 0.0026)).pt(p.arms)));
    let web = [on(t0 + 0.02, -off + 0.003), on(0.90, -0.0060), on(0.80, 0.0), on(t0 - 0.04, 0.0)].map(|q| vec2(-q.z, q.y)); let area: f32 = (0..4).map(|i| web[i].perp_dot(web[(i + 1) % 4])).sum(); let mut web = web.to_vec(); if area < 0.0 { web.reverse(); } a.add(flip(plate(&web, &[], 0.0130, 0.0020).pt(p.arms)));
    // web welded to the arm on both sides, riveted to the palm through two flanges
    let bead: Vec<Vec3> = (0..=12).map(|i| { let u = lerp(t0 - 0.03, 0.84, i as f32 / 12.0); on(u, -half(u).1 * 0.98) + Vec3::X * 0.0072 }).collect(); if far == 0 { a.add(flip(tube(&bead, &(0..=12).map(|i| if i % 2 == 0 { 0.0034 } else { 0.0025 }).collect::<Vec<_>>(), 5).both().pt(p.steel))); }
    let n = if fluke { 4 } else { 2 }; let x = if fluke { 0.0150 } else { 0.0130 }; if far < 2 { a.add(flip(place(deck(&rrect(x, l * 0.33, 0.0150, l * 0.54, 0.0030, 1), &[], 0.0040, 0.0010).go(0.0, th * 0.5 + 0.0012, 0.0).both()).pt(p.crown))); }
    for i in 0..if far == 0 { n } else { 0 } { let f = l * lerp(0.13, 0.53, i as f32 / (n - 1) as f32); let head = turn(&[(0.0, 0.0), (0.0048, 0.0), (0.0030, 0.0026), (0.0, 0.0026)], 0.0, 8); a.add(flip(place(head.clone().go(x, th * 0.5 + 0.0030, f).both().with(head.rx(PI).go(x, -th * 0.5 + 0.0002, f).both())).pt(p.steel))); }
    // ground rim, thinner than the palm, nicked by use
    let side = |t: f32, o: f32| vec2(lerp(0.0130, w + 0.0060, t) - o, lerp(l + 0.0045, l * 0.36 - 0.0010, t) - o * 0.4); let end = vec2(w + 0.0030, l * 0.36 - 0.0140); let inn = vec2(w - 0.0140, l * 0.36 - 0.0100); let nick = |c: f32, o: f32| [side(c - 0.030, 0.0), side(c, o), side(c + 0.022, 0.0)];
    let mir = |v: Vec2| vec2(-v.x, v.y); let mut rim = vec![vec2(0.0, l * 0.70), inn, end, side(1.0, 0.0)]; if fluke { rim.extend(nick(0.66, 0.0046).into_iter().rev()); rim.extend(nick(0.30, 0.0022).into_iter().rev()); } rim.push(side(0.0, 0.0)); rim.push(mir(side(0.0, 0.0))); if fluke { rim.extend(nick(0.48, 0.0050).map(mir)); } rim.extend([mir(side(1.0, 0.0)), mir(end), mir(inn)]);
    if far < 2 { a.add(flip(place(deck(&rim, &[], 0.0052, 0.0014)).pt(p.steel))); }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib kedge -- --include-ignored`: side, slot-size silhouette, three quarters, crane orange, next to gear/pickaxe.
    #[test]
    #[ignore = "writes shots/pal_gear/kedge_detail.png"]
    fn kedge_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); println!("tris {} lo {lo:?} hi {hi:?}", m.tris()); let old = crate::guns::pickaxe::build().0; let (a, b) = old.bounds(); println!("pickaxe tris {} lo {a:?} hi {b:?}", old.tris());
        let matte = |m: MeshData| m.map(|v| if v.mat == Mat::GunMetal as u8 || v.mat == Mat::MetalBare as u8 { v.mat = Mat::GunPolymer as u8 }); let c = vec3(0.0, 0.127, 0.0);
        let view = |m: &MeshData, dir: Vec3, t: Vec3, k: f32, size: (u32, u32)| render(std::slice::from_ref(m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size, ground: false, transparent: false });
        let (m, old, crane) = (matte(m), matte(old), matte(finish(asm(&CRANE)).0)); let mut o = Image::new(1800, 1500); for p in o.px.iter_mut() { *p = [255; 4] }
        o.blit(&view(&m, Vec3::X, c, 4.0, (700, 800)), 0, 0); o.blit(&view(&old, Vec3::X, c, 4.0, (700, 800)), 700, 0);
        for (i, (m, d, t, k)) in [(&m, vec3(0.8, 0.35, 0.8), c, 4.3), (&m, vec3(-0.75, 0.30, -0.80), c, 4.3), (&crane, vec3(-0.75, -0.10, 1.0), vec3(0.0, 0.36, 0.0), 2.6)].into_iter().enumerate() { o.blit(&view(m, d, t, k, (600, 700)), i as u32 * 600, 800); }
        for (n, m) in [&m, &old].into_iter().enumerate() { let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 4.4, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true }); let n = n as u32;
            for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
                for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 20 + n * 390) * 1800 + 1440 + x * 5 + k) as usize] = px } } o.px[((y + 345 + n * 390) * 1800 + 1440 + x) as usize] = px } } }
        o.save_png("../../shots/pal_gear/kedge_detail.png").expect("saved");
        let mut o = Image::new(1600, 1200); for (i, (d, t)) in [(vec3(1.0, 0.45, 0.55), vec3(0.0, 0.42, 0.0)), (vec3(-1.0, 0.25, -0.35), vec3(0.0, 0.42, 0.0)), (vec3(0.9, -0.35, -0.25), vec3(0.0, 0.31, 0.22)), (vec3(1.0, 0.15, -0.35), vec3(0.0, 0.08, 0.0))].into_iter().enumerate() { o.blit(&view(&m, d, t, 1.7, (800, 600)), i as u32 % 2 * 800, i as u32 / 2 * 600); } o.save_png("../../shots/pal_gear/kedge_close.png").expect("saved");
        let mut o = Image::new(1600, 700); for (i, l) in lods(&PLAIN).into_iter().skip(1).enumerate() { o.blit(&view(&matte(l.0), vec3(0.8, 0.35, 0.8), vec3(0.0, 0.30, 0.0), 2.6, (800, 700)), i as u32 * 800, 0); } o.save_png("../../shots/pal_gear/kedge_lods.png").expect("saved");
    }
    /// The tool replaces gear/pickaxe in the same swing: same height, reach and grip points, budget of a pickaxe.
    #[test]
    fn kedge_fits_the_swing() {
        let m = build().0; assert!((8_000..=12_000).contains(&m.tris()), "{} tris", m.tris()); let (a, b) = m.bounds(); let (c, d) = crate::guns::pickaxe::build().0.bounds(); let e = (a - c).abs().max((b - d).abs()) * 1000.0; println!("bounds differ {e:.1} mm"); assert!(e.y < 15.0 && e.z < 45.0, "{e:?} mm");
        if std::env::var_os("PAL_SWEEP").is_some() { for (k, e) in [(1u8, [0.0008, 0.0012, 0.0016, 0.0020]), (2, [0.0016, 0.0024, 0.0030, 0.0040])] { let m = finish(level(&PLAIN, k)).0; println!("sweep level {k} {} {:?}", m.tris(), e.map(|e| (e, reduce(&m, if k == 1 { 0.014 } else { 0.030 }, e).tris()))) } }
        let l: Vec<usize> = lods(&PLAIN).iter().map(|l| l.0.tris()).collect(); println!("lods {l:?}"); assert!((2_500..=3_500).contains(&l[1]) && (800..=1_300).contains(&l[2]), "{l:?}");
        let o = crate::guns::pickaxe::S; assert_eq!((S.left_hand, S.eject, S.mag), (o.left_hand, o.eject, o.mag)); let q = S.muzzle; let near = m.idx.chunks(3).flat_map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); [a, b, c, (a + b + c) / 3.0, (a + b) * 0.5, (b + c) * 0.5] }).map(|v| v.distance(q)).fold(f32::MAX, f32::min); println!("socket muzzle {:.1} mm", near * 1000.0); assert!(near < 0.006);
    }
}
