//! Conifers, palms and the dead tree.
//! Conifer: a leaning trunk with separate drooping skirts of boughs. A bough is a bent inverted-V needle strip with smaller side boughs.
//! Palm: ringed curved trunk with fronds made of real leaflet triangles. Leaflets use Mat::Leaves with uvs inside the opaque centre of the card,
//! so they get two-sided translucent foliage lighting and never depend on the leaf outline.
//! Every LOD comes from the same generator with fewer and bigger parts.
use super::{util::*, Entry};
use glam::*;
use pal_core::{math::*, mesh::*, Mat, Shape};
use std::f32::consts::TAU;

const DIST: [f32; 4] = [32.0, 85.0, 240.0, 1100.0];
/// Centre of the part of the Leaves card that is opaque in every direction for ~0.1 uv: solid shapes sample here to get foliage lighting without holes.
const SOLID: Vec2 = Vec2::new(0.49, 0.45);
const SNOW: Rgb = [250, 252, 255];
const SNOW_SHADE: Rgb = [204, 220, 242];
/// Snow on the branches: `true` = one cushion per bough with a scalloped rim (`drift`), `false` = the older separate mounds (`lump`).
const CUSHIONS: bool = true;
/// One ring of a cushion: (points per point of the ring inside it, distance from the middle 0..1).
type Ring = (u32, f32);

// ---------------------------------------------------------------- conifers

/// Sector of a crown with shorter or missing boughs: tiers from..to (0..1), azimuth, half width in radians, length factor.
type Gap = (f32, f32, f32, f32, f32);
/// `irr` 0..1 breaks the tiers up into clumps, `prof(t)` is the crown outline (0 = lowest tier, 1 = top), `slope` the bough angle at (bottom, top).
struct Pine { seed: u64, h: f32, r: f32, y0: f32, tiers: usize, reach: f32, n: (f32, f32), prof: fn(f32) -> f32, slope: (f32, f32), droop: f32, irr: f32, wide: f32, lean: f32, bark: Rgb, dark: Rgb, mid: Rgb, lite: Rgb, snow: bool, sides: usize,
    /// `foot` = where this stem starts (a second leader grows out of the first), `cut` = part of the height that is left (< 1: broken top), `lean_h` = height the lean is measured on,
    /// `bends` = (from y, azimuth, sideways shift), `snag` = length of dead lower limbs, `root` = flare, `far` = tiers in the last LOD.
    foot: f32, cut: f32, lean_h: f32, bends: &'static [(f32, f32, f32)], gaps: &'static [Gap], snag: f32, root: f32, far: usize, /** width of the far core as a share of the crown */ body: f32 }
const PINE: Pine = Pine { seed: 1, h: 10.0, r: 0.27, y0: 1.8, tiers: 10, reach: 3.0, n: (10.0, 6.0), prof: |t| 0.18 + 0.82 * (1.0 - t), slope: (-0.14, -0.02), droop: 0.42, irr: 0.12, wide: 1.0, lean: 0.112, bark: PINE_BARK, dark: [37, 84, 72], mid: [0, 94, 65], lite: [0, 112, 61], snow: false, sides: 2, foot: 0.0, cut: 1.0, lean_h: 0.0, bends: &[], gaps: &[], snag: 0.0, root: 0.85, far: 9, body: 0.27 };

#[derive(Clone, Copy)]
struct Bough { o: Vec3, d: Vec3, len: f32, slope: f32, droop: f32, tier: f32, jit: f32 }
impl Bough {
    /// Out from the trunk, sagging under its weight, tip lifting again.
    fn at(&self, s: f32) -> Vec3 { self.o + self.d * self.len * s * (1.0 - 0.08 * s * s) + Vec3::Y * self.len * (self.slope * s - self.droop * s * s + 0.42 * self.droop * s.powi(5)) }
    fn path(&self, a: f32, b: f32, n: usize) -> Vec<Vec3> { (0..n).map(|i| self.at(lerp(a, b, i as f32 / (n - 1) as f32))).collect() }
    fn side(&self) -> Vec3 { self.d.cross(Vec3::Y) }
}

impl Pine {
    fn axis(&self, y: f32) -> Vec3 { let h = if self.lean_h > 0.0 { self.lean_h } else { self.h }; let t = y.max(0.0) / h; let q = self.seed as f32; self.bends.iter().map(|(from, a, off)| hdir(*a) * *off * smoothstep(0.0, 1.0, (y - from) / 1.8)).sum::<Vec3>() + vec3(self.lean * h * t.powf(1.3) + 0.05 * (y * 0.9 + q).sin() * t, y, 0.06 * (y * 0.7 + q * 2.0).sin() * t) }
    fn radius(&self, y: f32) -> f32 { self.r * (1.0 - 0.96 * saturate(y / self.h)).max(0.03).powf(1.15) }
    /// `k` scales boughs per tier, `step` merges tiers.
    fn boughs(&self, k: f32, tiers: usize) -> Vec<Bough> {
        let mut r = Rng::new(self.seed); let mut o = vec![]; let mut ph = r.f() * TAU; let top = self.h * 0.93 * self.cut;
        let tier: Vec<(f32, f32)> = (0..self.tiers).map(|_| (r.range(-1.0, 1.0), r.range(-1.0, 1.0))).collect();
        // tiers sit closer together where the crown is narrow, so skirts keep the same proportions all the way up
        let wt = |i: usize| 0.30 + (self.prof)(i as f32 / (tiers - 1) as f32); let sum: f32 = (0..tiers - 1).map(wt).sum(); let mut acc = 0.0;
        for i in 0..tiers { let t = i as f32 / (tiers - 1) as f32; let gap = (top - self.y0) * wt(i) / sum; let y0 = self.y0 + (top - self.y0) * acc / sum; acc += wt(i); let j = tier[((t * (self.tiers - 1) as f32).round() as usize).min(self.tiers - 1)];
            let y = y0 + j.0 * gap * 0.32 * self.irr * (1.0 - t);
            let reach = self.reach * (self.prof)(t) * (1.0 + j.1 * (0.07 + 0.24 * self.irr)); let n = (lerp(self.n.0, self.n.1, t) * k).round().max(4.0) as usize; ph += 2.4; let bias = r.f() * TAU;
            for b in 0..n { let a = ph + (b as f32 + r.range(-0.26, 0.26)) / n as f32 * TAU; let lop = 1.0 - self.irr * 0.38 * (0.5 + 0.5 * (a - bias).cos());
                let len = reach * r.range(0.86, 1.1) * lop * (1.0 + 0.07 * a.cos()) * self.gaps.iter().map(|g| if t >= g.0 && t <= g.1 && wrap_angle(a - g.2).abs() < g.3 { g.4 } else { 1.0 }).product::<f32>(); let yb = y + r.range(-0.5, 0.5) * gap * (0.22 + 0.5 * self.irr) * (1.0 - t * 0.6);
                o.push(Bough { o: self.axis(yb), d: hdir(a), len, slope: lerp(self.slope.0, self.slope.1, t) + r.range(-0.07, 0.07), droop: self.droop * r.range(0.85, 1.15) * (1.0 - 0.25 * t), tier: t, jit: r.f() - 0.5 }); } }
        o
    }
    /// Half width of a bough: short upper boughs are relatively broader.
    fn hw(&self, b: &Bough) -> f32 { (b.len * 0.27 + 0.13) * self.wide }
    /// Shorter, steeper, darker ring hanging below the main boughs: gives each skirt its depth.
    fn under(&self, b: &Bough) -> Bough { Bough { o: b.o - Vec3::Y * b.len * 0.05, d: Quat::from_rotation_y(0.34 + b.jit * 0.2) * b.d, len: b.len * 0.76, slope: b.slope - 0.36 - 0.26 * b.tier, droop: b.droop * 0.7, jit: b.jit - 0.55, ..*b } }
    fn wind(&self, p: Vec3, s: f32) -> u8 { let h = saturate(p.y / self.h); (105.0 * h * h + 75.0 * s * s * h.sqrt()).min(220.0) as u8 }
    /// Needle colour ramp. The renderer opens dark leaves by itself, so these are close to the final look.
    fn tint(&self, k: f32) -> Rgb { if k < 0.5 { mix_rgb(self.dark, self.mid, k * 2.0) } else { mix_rgb(self.mid, self.lite, k * 2.0 - 1.0) } }
    /// Needle strip along `path`; `s0..s1` is where it sits on the way from trunk (0) to skirt edge (1).
    fn needles(&self, b: &Bough, path: &[Vec3], side: Vec3, hw: f32, s0: f32, s1: f32, cols: u32) -> MeshData {
        strip(path, side, cols, |t| hw * (0.90 - 0.46 * t.powf(1.5)), |t| hw * (0.52 + 0.16 * t), Mat::Needles, |t, e, p, nn, v| {
            let s = saturate(lerp(s0, s1, t) + e.abs() * 0.16 * (1.0 - t)); let k = saturate(0.04 + 0.80 * s.powf(1.25) + 0.13 * b.tier + b.jit * 0.22); let c = self.tint(k);
            let c = if self.snow { mix_rgb(c, SNOW, (0.05 + 0.24 * self.load(b)) * smoothstep(0.35, 1.0, s)) } else { c }; let ao = lerp(0.52, 1.0, s.powf(0.8)) * (0.90 + 0.10 * b.tier);
            v.col = [c[0], c[1], c[2], (255.0 * ao) as u8]; v.set_n(b.d * 0.60 + Vec3::Y * 0.62 + nn * 0.75); v.wind = self.wind(p, s); })
    }
    /// How much snow a bough holds, 0 bare .. 1 laden: the wind comes from -X, so that side and the upper tiers carry more, and every bough has its own luck.
    fn load(&self, b: &Bough) -> f32 { saturate(0.54 - 0.30 * b.d.x + 0.24 * (b.tier - 0.35) + 0.66 * b.jit) }
    /// One soft mound of snow on the needles of `b` (strip half width `hw`): centre at fraction `s` of the length and `u` (-1..1) across, half axes `r` along and across, height `th`.
    /// `rings` = (radius, height) from the crest outwards; the rim is scalloped and dips in and out of the needles, so that they poke through its lower edge.
    /// `ragged` doubles the points of the rim and cuts a notch at every third: blunt lobes, no straight edges on the boughs a player stands next to.
    fn lump(&self, b: &Bough, hw: f32, s: f32, u: f32, r: Vec2, th: f32, n: u32, rings: &[(f32, f32)], ragged: bool) -> MeshData {
        let mut m = MeshData::new(); let sd = b.side(); let id = (b.jit * 9000.0 + s * 700.0) as i32; let w = |t: f32| hw * (0.90 - 0.46 * t.clamp(0.0, 1.0).powf(1.5)); let cu = u * w(s); let ph = hash2(id, 7, 3) * TAU;
        let count = |k: usize| if k == 0 { 1 } else if ragged && k == rings.len() { 2 * n } else { n };
        for (k, &(rho, h)) in [(0.0, 1.0)].iter().chain(rings).enumerate() { let rim = k == rings.len(); let cnt = count(k); for i in 0..cnt {
            let a = i as f32 / cnt as f32 * TAU; let (sa, ca) = a.sin_cos(); let j = hash2(id, i as i32, 11); let notch = rim && cnt > n && i % 3 == 2;
            let lobe = 1.0 + rho * (0.13 * (a * 3.0 + ph).sin() + if rim { 0.08 } else { 0.16 } * (j - 0.5)) - if notch { 0.16 + 0.16 * j } else { 0.0 }; let rr = rho * lobe;
            let q = (s + ca * r.x * rr / b.len).min(0.96); let x = (cu + sa * r.y * rr).clamp(-0.90 * w(q), 0.90 * w(q)); let tan = (b.at(q + 0.03) - b.at(q - 0.03)).normalize_or(b.d); let up = sd.cross(tan); let out = (up * 0.70 + Vec3::Y * 0.30).normalize();
            // the strip falls away on both sides of its stem; the crest of the mound bridges that, its rim lies on it
            let fall = hw * (0.52 + 0.16 * q.clamp(0.0, 1.0)) * x.abs() / w(q); let e = rho.min(1.0); let lift = if notch { 0.16 * th } else if rim { lerp(-0.60, -0.05, hash2(id, i as i32, 5)) * th } else { th * h * (0.90 + 0.20 * hash2(id, i as i32, 5 + k as u32)) };
            let p = b.at(q) + sd * x - up * fall * lerp(0.60, 1.0, e * e) + out * lift; let c = mix_rgb(SNOW_SHADE, SNOW, saturate(1.04 - 0.62 * e.powi(3) - 0.10 * ca * e + 0.08 * b.tier));
            let mut v = Vertex::new(p, out * (1.0 - 0.80 * e * e) + (tan * ca + sd * sa) * e, vec2(p.x, p.z) / 5.0); v.mat = Mat::Snow as u8; v.col = [c[0], c[1], c[2], (255.0 * (1.0 - 0.24 * e.powi(3)) * lerp(0.80, 1.0, saturate(q))) as u8];
            v.wind = self.wind(p, saturate(q)); m.verts.push(v) } }
        for i in 0..count(1) { m.idx.extend([0, 1 + (i + 1) % count(1), 1 + i]) }
        let mut a = 1; for k in 1..rings.len() { let b = a + n; for i in 0..n { let j = (i + 1) % n;
            if count(k + 1) > n { let (o, mid, p) = (b + 2 * i, b + 2 * i + 1, b + 2 * j); m.idx.extend([a + i, mid, o, a + i, a + j, mid, a + j, p, mid]) } else { m.idx.extend([a + i, a + j, b + i, a + j, b + j, b + i]) } } a = b } m
    }
    /// The snow of one bough: two or three sizes of flat mounds that run into each other and make one lobed drift, thin towards the trunk; `fine` = the near LOD.
    fn snowfall(&self, b: &Bough, hw: f32, fine: bool) -> MeshData {
        const DOME: &[(f32, f32)] = &[(0.66, 0.78), (1.05, 0.0)];
        let mut m = MeshData::new(); let l = self.load(b); let h = |k: u32| hash2((b.jit * 9000.0) as i32, (b.len * 700.0) as i32, k); let sg = if h(1) < 0.5 { -1.0 } else { 1.0 }; let small = b.len < 0.8; let e = if self.tiers < 8 { 1 } else { 0 };
        let near = fine && (b.tier < 0.55 || self.tiers < 8); let long = b.len > 1.75 || self.tiers < 8; let r = vec2(0.10 + 0.150 * b.len, self.hw(b) * 0.45); let th = 0.07 + 0.046 * b.len;
        let mut put = |s: f32, u: f32, k: f32, n: u32, ragged: bool| { m.append(&self.lump(b, hw, s, u * sg, r * k, th * (0.4 + 0.6 * k), n, if fine { DOME } else { &DOME[1..] }, ragged)); };
        if l < 0.16 { return m }
        if l < 0.34 { put(0.52 + 0.28 * h(2), 0.12, 0.52 + 0.18 * h(3), if fine { 5 + e } else { 4 }, false); return m }
        if small { put(0.60, 0.05, 1.05 + 0.2 * h(3), if fine { 6 } else { 5 }, false); return m }
        if l < 0.60 { put(0.66 + 0.08 * h(2), 0.12, 0.86 + 0.14 * h(3) + if fine { 0.0 } else { 0.18 }, if fine { 7 } else { 6 }, near); if fine && (e > 0 || b.tier < 0.30) { put(0.42, -0.22, 0.62, 5 + e, false) } return m }
        if !fine { put(0.48, 0.06, 1.25, 7, false); put(0.76, -0.12, 1.0, 6, false); return m }
        put(0.58 + 0.06 * h(2), 0.12, 1.02 + 0.14 * h(3), 7 + 2 * e, near); put(0.82, -0.24, 0.76, 5 + 2 * e, near && (e > 0 || long)); if long { put(0.36 + 0.04 * h(4), -0.20, 0.66, 5 + e, false) } m
    }
    /// One cushion of snow along `b`: middle at fraction `c` of its length, half length `l` (fraction), height `th`; as wide as the needles let it be.
    /// The surface is a smooth function of (distance from the middle, angle), so the normals come from the cushion and not from its few triangles.
    /// The rim swells into round lobes that hang over the needles, with narrow notches between them where the needles show.
    fn drift(&self, b: &Bough, hw: f32, c: f32, l: f32, th: f32, n: u32, rings: &[Ring]) -> MeshData {
        let mut m = MeshData::new(); let sd = b.side(); let id = (b.jit * 9000.0) as i32; let ph = hash2(id, 7, 3); let w = |t: f32| hw * (0.90 - 0.46 * t.clamp(0.0, 1.0).powf(1.5));
        let rim: u32 = n * rings.iter().map(|r| r.0).product::<u32>(); let lobes = (rim / 5).max(3); let lobe = |a: f32| { let t = (a / TAU).rem_euclid(1.0) * lobes as f32; let f = t.fract(); (4.0 * f * (1.0 - f), hash2(id, t as i32 % lobes as i32, 21)) };
        let at = |rho: f32, a: f32| -> (Vec3, f32) {
            let (sa, ca) = a.sin_cos(); let (swell, luck) = lobe(a); let r = rho * lerp(1.0, 0.90 + swell * (0.10 + 0.08 * luck), rho * rho) * (1.0 + 0.36 * (sa * ca).powi(2)); let q = c + l * r * ca; let width = w(q); let waist = 1.0 - 0.20 * (0.5 + 0.5 * ((q * 2.3 + ph) * TAU).cos());
            let u = r * sa * 0.88 * waist; let nose = ca.max(0.0).powi(2); let tan = (b.at(q + 0.03) - b.at(q - 0.03)).normalize_or(b.d); let up = sd.cross(tan);
            // the needles fold down along their stem; the snow bridges that fold with a round back, and its outer end hangs over as a nose
            let fold = lerp(u * u * 0.86 + 0.14 * u.abs() * rho, 0.32, nose * rho * rho * rho); let puff = (1.0 - rho.min(1.0).powf(2.0 + 2.2 * nose)).sqrt() * (0.76 + 0.48 * noise3(vec3(q * 3.4, u * 1.4, ph * 40.0), 5)) * (1.0 + 0.25 * rho * rho * (swell - 0.6));
            let tuck = smoothstep(0.80, 1.0, rho) * (0.32 * swell + 0.02); (b.at(q) + sd * u * width - up * hw * (0.52 + 0.16 * q.clamp(0.0, 1.0)) * fold + (up * 0.70 + Vec3::Y * 0.30) * th * (puff - tuck), q) };
        let mut cnt = 1; let mut start = 0;
        for (k, &(mul, rho)) in [(1, 0.0)].iter().chain(rings).enumerate() { let inner = cnt; let from = start; start = m.verts.len() as u32; cnt = if k == 0 { 1 } else if k == 1 { n * mul } else { cnt * mul };
            for i in 0..cnt { let a = (i as f32 / cnt as f32 + 0.5 / n as f32) * TAU; let (p, q) = at(rho, a); let h = 0.5 * TAU / cnt.max(6) as f32; let up = Vec3::Y * 0.6 + b.d * 0.2;
                let nn = if k == 0 { (at(0.2, 0.0).0 - at(0.2, 0.5 * TAU).0).cross(at(0.2, -0.25 * TAU).0 - at(0.2, 0.25 * TAU).0) } else { (at((rho + 0.10).min(1.0), a).0 - at(rho - 0.12, a).0).cross(at(rho, a - h).0 - at(rho, a + h).0) }; let nn = nn.normalize_or(up); let nn = if nn.dot(up) < -0.2 { -nn } else { nn };
                let (swell, _) = lobe(a); let c = mix_rgb(SNOW_SHADE, SNOW, saturate(1.04 - (0.62 - 0.16 * swell) * rho.powi(3) + 0.08 * b.tier));
                let mut v = Vertex::new(p, nn + up * 0.35, vec2(p.x, p.z) / 5.0); v.mat = Mat::Snow as u8; v.col = [c[0], c[1], c[2], (255.0 * (1.0 - 0.26 * rho.powi(3)) * lerp(0.80, 1.0, saturate(q))) as u8]; v.wind = self.wind(p, saturate(q)); m.verts.push(v) }
            if k == 1 { for i in 0..cnt { m.idx.extend([0, start + (i + 1) % cnt, start + i]) } }
            if k > 1 { for i in 0..inner { let (a, b) = (from + i, from + (i + 1) % inner); let o = |j: u32| start + (i * mul + j) % cnt; let half = mul / 2; for j in 0..mul { m.idx.extend([if j < mul - half { a } else { b }, o(j + 1), o(j)]) } m.idx.extend([a, b, o(mul - half)]) } } }
        m
    }
    /// The snow of one bough as a cushion whose size follows `load`; `fine` = the near LOD.
    fn cushion(&self, b: &Bough, hw: f32, fine: bool) -> MeshData {
        const FULL: &[Ring] = &[(1, 0.50), (2, 0.866), (2, 1.0)]; const LOW: &[Ring] = &[(1, 0.707), (2, 1.0)]; const FAR: &[Ring] = &[(1, 1.0)];
        let l = self.load(b); let h = |k: u32| hash2((b.jit * 9000.0) as i32, (b.len * 700.0) as i32, k); let few = self.tiers < 8; let th = 0.10 + 0.066 * b.len; let close = few || b.tier < 0.55; let high = b.o.y > 5.0;
        if l < 0.16 { return MeshData::new() }
        if l < 0.34 { let c = 0.50 + 0.26 * h(2); return self.drift(b, hw * 0.56, c, (0.15 + 0.07 * h(3)).min(0.96 - c), th * 0.74, if fine { if high { 5 } else { 7 } } else { 4 }, if fine { LOW } else { FAR }) }
        if b.len < 0.8 { return self.drift(b, hw * 0.96, 0.64, 0.37, th * 0.85, if fine { if high { 5 } else { 7 } } else { 5 }, if fine { LOW } else { FAR }) }
        let laden = l >= 0.60; let (c, half) = if laden { (0.62, 0.385) } else { (0.71 + 0.03 * h(2), 0.27 + 0.04 * h(3)) };
        let n = if !fine { if laden { 13 } else { 6 } } else if !close { if laden { 7 } else { 6 } } else if laden { if few { 8 } else { 7 } } else { 6 };
        self.drift(b, hw * if laden { 0.92 } else { 0.84 }, c, half, th * if laden { 1.0 } else { 0.86 }, n, if !fine { FAR } else if close { FULL } else { LOW })
    }
    fn trunk(&self, segs: u32, rings: usize) -> MeshData {
        let ph = self.seed as f32; let y = |t: f32| lerp(if self.foot > 0.0 { self.foot } else { -0.45 }, self.h * 0.985 * self.cut, t.powf(1.35)); let path: Vec<Vec3> = (0..rings).map(|i| { let q = y(i as f32 / (rings - 1) as f32); self.axis(q).with_y(q) }).collect(); let col = bark_col(self.bark, if self.snow { 0.0 } else { 0.55 }, ph); let y0 = self.y0;
        let m = limb(&path, segs, |t, a| self.radius(y(t)) * flare(y(t), a, self.r * 2.6, self.root, 5.0, ph) * (1.0 + 0.05 * (a * 4.0 + y(t) * 0.8 + ph).sin()), |t, a, p, n| { let c = col(t, a, p, n); if self.snow { mix_rgb(c, SNOW, 0.85 * smoothstep(0.42, 0.10, p.y + 0.12 * (a * 3.0).sin()) + 0.55 * smoothstep(0.35, 0.75, (a - 2.6).cos() + 0.3 * noise3(p * 2.0, 3)) * smoothstep(0.3, 1.0, p.y)) } else { c } }, |_| 0.0)
            .map(|v| { let p = v.p(); v.wind = self.wind(p, 0.0); v.col[3] = (255.0 * lerp(1.0, 0.66, smoothstep(y0 - 1.2, y0 + 0.6, p.y)) * (0.70 + 0.30 * saturate((p.y + 0.1) / 0.7))) as u8 });
        if self.cut < 1.0 && segs > 5 { snap(m, segs, Vec3::Y, self.radius(self.h * self.cut), &mut Rng::new(self.seed + 21)) } else { m }
    }
    /// Bare snapped twigs on the lower trunk.
    fn stubs(&self, n: usize) -> MeshData {
        let mut r = Rng::new(self.seed + 5); let mut m = MeshData::new(); let col = bark_col(if self.snag > 0.0 { [168, 150, 134] } else { mul_rgb(self.bark, 0.92) }, 0.0, 0.0);
        for i in 0..n { let y = lerp(self.y0 * 0.42, self.y0 + 0.5, (i as f32 + r.f()) / n as f32); let a = i as f32 * 2.4 + r.f(); let l = if self.snag > 0.0 { self.snag * r.range(0.45, 1.1) } else { r.range(0.25, 0.7) }; let o = self.axis(y); let d = hdir(a); let rr = self.radius(y); m.append(&limb(&[o + d * rr * 0.6, o + d * (rr + l * 0.5) + Vec3::Y * l * 0.06, o + d * (rr + l) - Vec3::Y * l * 0.10], 4, |t, _| (0.026 + 0.022 * l) * (1.0 - 0.55 * t), &col, |_| self.wind(o, 0.0) as f32)); } m
    }
    /// Distant skirts: every bough becomes one solid tooth (2 tris) of a star-shaped cone, dark in the notches and light at the points.
    /// Laden teeth of snowy trees use Mat::Snow, bare ones stay green. `reach` = tooth length relative to the bough, `lite` = tone of the points.
    fn skirts(&self, bs: &[Bough], lift: f32, reach: f32, lite: f32) -> MeshData {
        let mut m = MeshData::new(); let mut i = 0;
        while i < bs.len() { let n = bs[i..].iter().take_while(|b| b.tier == bs[i].tier).count(); let half = TAU / n as f32 * 0.5;
            for b in &bs[i..i + n] { if b.len < BARE { continue } let k = m.verts.len() as u32; let top = self.axis(b.o.y + b.len * lift);
                let notch = |sg: f32| { let d = Quat::from_rotation_y(-sg * half) * b.d; Bough { d, ..*b }.at(0.62 * reach) - Vec3::Y * b.len * 0.12 }; let tip = b.at(1.03 * reach) - Vec3::Y * b.len * 0.05; let green = if reach < 1.0 { 0.0 } else { 1.0 }; let ld = smoothstep(0.22, 0.72, self.load(b)); let soft = self.snow && CUSHIONS && reach < 1.0; let sd = b.side();
                for (p, c, sn, s, ao, w) in [(top, self.tint(lite * (0.32 + 0.2 * b.tier)), 1.0, 0.35, 0.80, 0.2), (notch(1.0), self.tint(0.20), if soft { 0.55 } else { 1.0 - green }, 0.6, if soft { 0.74 } else { 0.62 }, 0.5), (tip, self.tint(saturate(lite + 0.12 * b.tier + 0.2 * b.jit)), 1.0 - 0.80 * green, 1.0, 1.0, 0.9), (notch(-1.0), self.tint(0.20), if soft { 0.55 } else { 1.0 - green }, 0.6, if soft { 0.74 } else { 0.62 }, 0.5)] {
                    let d = (p - self.axis(p.y)).with_y(0.0).normalize_or(b.d); let mut v = Vertex::new(p, d * 0.75 + b.d * 0.35 + Vec3::Y * 0.62 + if soft { sd * sd.dot(p - top).signum() * if s == 0.6 { 0.7 } else { 0.0 } } else { Vec3::ZERO }, SOLID + vec2(s - 0.5, w - 0.5) * 0.03); let c = if self.snow { mix_rgb(c, SNOW, if reach < 1.0 { sn * lerp(if soft { 0.34 } else { 0.10 }, 1.0, ld) } else { lerp(0.05, 0.50, ld) + lerp(0.10, 0.46, ld) * sn }) } else { c }; v.mat = if self.snow && ld > 0.40 { v.uv = [p.x / 5.0, p.z / 5.0]; Mat::Snow } else { Mat::Leaves } as u8; v.col = [c[0], c[1], c[2], (255.0 * ao) as u8]; v.wind = self.wind(p, s); m.verts.push(v) }
                m.idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]); }
            i += n; }
        m
    }
    /// Solid inner cone for the far LODs: hides the trunk and closes the gaps between open tiers.
    fn core(&self, segs: u32, k: f32, tone: f32) -> MeshData {
        let mut m = MeshData::new(); let top = self.h * 0.93 * self.cut; let w = segs + 1; for i in 0..3u32 { let t = i as f32 * 0.5; let y = lerp(self.y0 - 0.12 * self.reach, top, t); let o = self.axis(y).with_y(y); let r = self.reach * (self.prof)(t) * k * if i == 0 { 0.8 } else { 1.0 };
            for s in 0..w { let d = hdir(s as f32 / segs as f32 * TAU); let c = self.tint(tone + 0.18 * t); let c = if self.snow { mix_rgb(c, SNOW_SHADE, 0.22) } else { c }; let mut v = Vertex::new(o + d * r, d + Vec3::Y * 0.35, SOLID + vec2(d.x, d.z) * 0.012); v.mat = Mat::Leaves as u8; v.col = [c[0], c[1], c[2], 170]; v.wind = self.wind(o, 0.3); m.verts.push(v) } }
        for i in 0..2 { for s in 0..segs { let a = i * w + s; m.idx.extend([a, a + w, a + 1, a + 1, a + w, a + w + 1]) } } m
    }
    /// Upright leader: a few narrow strips fanned round the trunk tip.
    fn leader(&self, n: usize, pts: usize, cols: u32) -> MeshData {
        let mut m = MeshData::new(); if self.cut < 1.0 { return m } let y = self.h * 0.885; let l = (self.h * 0.115 + 0.12).min(self.reach * 0.55 + 0.25); let y = (self.h + 0.12 - l).max(y);
        for i in 0..n { let a = i as f32 / n as f32 * TAU * if n == 2 { 0.5 } else { 1.0 } + 0.4; let d = hdir(a); let b = Bough { o: self.axis(y), d, len: l, slope: 1.0, droop: 0.0, tier: 1.0, jit: 0.2 }; let out = if n == 2 { 0.0 } else { 0.13 };
            let path: Vec<Vec3> = (0..pts).map(|k| { let t = k as f32 / (pts - 1) as f32; self.axis(y + l * t).with_y(y + l * t) + d * l * out * (t * 2.2).min(1.0) * (1.25 - t) }).collect(); m.append(&self.needles(&b, &path, b.side(), l * 0.21, 0.45, 1.0, cols)); }
        m
    }
    fn build(&self, shape_h: f32) -> Built {
        let mut lods = vec![]; let mut r = Rng::new(self.seed + 9);
        // near: main bough + side boughs, twigs, stubs
        let lean = self.snow && CUSHIONS; let mut m = if lean { self.trunk(10, 12) } else { self.trunk(12, 15) }; m.append(&self.stubs(if self.foot > 0.0 || self.y0 < 0.6 { 0 } else if self.y0 > 2.4 { 9 } else { 5 })).append(&self.leader(4, 4, 2)); let bark = bark_col(mul_rgb(self.bark, 0.8), 0.0, 1.0); let ns = self.sides;
        for b in self.boughs(1.0, self.tiers) { if b.len < BARE { continue } let hw = self.hw(&b); m.append(&self.needles(&b, &b.path(0.03, 1.0, 5), b.side(), hw, 0.0, 1.0, 2)); let u = self.under(&b); m.append(&if lean { self.needles(&u, &u.path(0.28, 1.0, 2), u.side(), hw * 0.95, 0.20, 0.85, 2) } else { self.needles(&u, &u.path(0.05, 1.0, 3), u.side(), hw * 0.95, 0.0, 0.85, 2) });
            if b.tier < 0.3 { m.append(&limb(&b.path(0.0, 0.62, if lean { 2 } else { 3 }).iter().map(|p| *p - Vec3::Y * 0.02).collect::<Vec<_>>(), 3, |t, _| self.r * 0.17 * (1.0 - 0.8 * t), &bark, |t| self.wind(b.o, t * 0.6) as f32)); }
            if self.snow { m.append(&if CUSHIONS { self.cushion(&b, hw, true) } else { self.snowfall(&b, hw, true) }); }
            if b.len < 0.5 { continue }
            for i in 0..ns { let sg = if (i % 2 == 0) == (b.jit > 0.0) { 1.0 } else { -1.0 }; let s = 0.26 + 0.42 * (i as f32 + r.f() * 0.6) / ns as f32; let a = sg * r.range(0.62, 0.95); let d = Quat::from_rotation_y(a) * b.d; let o = b.at(s); let l = b.len * (1.02 - s) * r.range(0.68, 0.86);
                let c = Bough { o: o - Vec3::Y * if lean && self.load(&b) > 0.34 { 0.075 } else { 0.03 } * b.len, d, len: l, slope: b.slope - b.droop * s * 1.5 + 0.05, droop: b.droop * 0.75, tier: b.tier, jit: b.jit + r.range(-0.3, 0.3) }; let e = s + (1.0 - s) * 0.95; m.append(&self.needles(&c, &c.path(0.0, 1.0, 3), c.side(), l * 0.34 * self.wide, s * 0.8, e, 2)); } }
        lods.push(m);
        // mid: same boughs, wider, one or two side boughs as short 2-point strips
        let mut m = self.trunk(7, 8); m.append(&self.leader(3, 3, 1)); if self.snag > 0.0 { m.append(&self.stubs(5)); }
        for (i, b) in self.boughs(0.92, self.tiers).iter().enumerate() { if b.len < BARE { continue } let hw = self.hw(b) * 1.3; m.append(&self.needles(b, &b.path(0.02, 1.02, 3), b.side(), hw, 0.0, 1.0, 2)); let u = self.under(b); m.append(&self.needles(&u, &u.path(0.05, 1.0, 2), u.side(), hw, 0.0, 0.85, 2)); if self.snow { m.append(&if CUSHIONS { self.cushion(b, hw, false) } else { self.snowfall(b, hw, false) }); }
            if b.len > 0.8 && !self.snow { let sg = if i % 2 == 0 { 1.0 } else { -1.0 }; let c = Bough { o: b.at(0.34), d: Quat::from_rotation_y(sg * 0.72) * b.d, len: b.len * 0.56, slope: b.slope - b.droop * 0.5, ..*b }; m.append(&self.needles(&c, &c.path(0.0, 1.0, 2), c.side(), c.len * 0.42 * self.wide, 0.3, 0.92, 2)); } }
        lods.push(m);
        // far: solid skirts carry the mass, one bent strip per bough feathers the edge
        let mut m = self.trunk(4, 4); let bs = self.boughs(0.56, self.tiers); m.append(&if self.snow { self.skirts(&bs, 0.26, 0.72, 0.6) } else { self.skirts(&bs, 0.24, 0.94, 0.52) }).append(&self.leader(2, 2, 1)).append(&self.core(6, self.body, 0.24));
        for mut b in bs { if b.len < BARE { continue } if self.snow { b.o.y -= 0.15 * b.len } m.append(&self.needles(&b, &b.path(0.05, 1.03, 3), b.side(), self.hw(&b) * 1.5, 0.12, 1.0, 1)); }
        lods.push(m);
        // horizon
        let t3 = self.far.min(self.tiers); let mut m = self.trunk(3, 2); m.append(&self.skirts(&self.boughs(0.55, t3), 0.34, 1.0, if self.snow { 0.62 } else { 0.58 })).append(&self.leader(2, 2, 1)); if self.foot <= 0.0 { m.append(&self.core(3, self.body * 1.1, 0.22)); }
        lods.push(m);
        finish(lods, stack(&|y| self.axis(y), &|y| self.radius(y) * 1.12 + 0.02, shape_h, 2))
    }
}
/// Shorter boughs than this are left out (see `Gap`).
const BARE: f32 = 0.24;
/// Switch distances, and a floor under the baked openness: the renderer multiplies it with its own occlusion, so anything lower ends up black.
fn finish(lods: Vec<MeshData>, shapes: Vec<Shape>) -> Built { Built { lods: lods.into_iter().map(|m| m.map(|v| v.col[3] = v.col[3].max(118))).zip(DIST).collect(), shapes } }
/// A second stem on the same tree: its meshes join, the first one keeps the colliders.
fn join(mut a: Built, b: Built) -> Built { for (x, y) in a.lods.iter_mut().zip(&b.lods) { x.0.append(&y.0); } a }
/// `n` vertical cylinders following a curved trunk from just below ground to `h`.
fn stack(axis: &dyn Fn(f32) -> Vec3, rad: &dyn Fn(f32) -> f32, h: f32, n: usize) -> Vec<Shape> { (0..n).map(|i| { let (a, b) = (h * i as f32 / n as f32, h * (i + 1) as f32 / n as f32); let c = axis((a + b) * 0.5); let y = if i == 0 { -0.4 } else { a }; Shape::Cyl { c: vec3(c.x, y, c.z), r: rad((a + b) * 0.5), h: b - y } }).collect() }

const PINE_BARK: Rgb = [156, 118, 94];
/// Spire: slim, many tight tiers, boughs hanging steeply.
fn pine_a() -> Built { Pine { seed: 101, h: 11.8, r: 0.27, y0: 1.9, tiers: 12, reach: 2.75, n: (10.0, 5.0), prof: |t| 0.18 + 0.82 * (1.0 - t).powf(1.05), slope: (-0.36, -0.10), droop: 0.30, ..PINE }.build(5.0) }
/// Fir: broad shoulders, few open tiers of rising boughs, a kinked stem and a hole on the weather side.
fn pine_b() -> Built { Pine { seed: 117, h: 8.8, r: 0.29, y0: 1.5, tiers: 7, reach: 3.5, n: (11.0, 6.0), prof: |t| 0.20 + 0.80 * (1.0 - t * t * 0.55 - t * 0.45), slope: (0.02, 0.26), droop: 0.40, irr: 0.34, wide: 1.06, lean: 0.13, bends: &[(3.4, 3.3, 0.42), (6.2, 0.4, 0.30)], gaps: &[(0.28, 0.55, 2.75, 0.72, 0.26)], body: 0.34, bark: [150, 118, 96], dark: [39, 87, 65], mid: [0, 99, 58], lite: [2, 117, 51], far: 7, ..PINE }.build(4.0) }
/// About 4 m, skirts to the ground, boughs still reaching up.
fn pine_young() -> Built { Pine { seed: 163, h: 4.1, r: 0.10, y0: 0.32, tiers: 8, reach: 1.72, n: (10.0, 6.0), prof: |t| 0.20 + 0.80 * (1.0 - t).powf(0.85), slope: (-0.08, 0.22), droop: 0.52, irr: 0.16, wide: 1.30, lean: 0.08, dark: [42, 95, 69], mid: [0, 106, 60], lite: [19, 122, 50], far: 7, ..PINE }.build(2.6) }
/// Veteran: the top snapped off long ago and a side shoot took over; dead limbs below, tiers missing, wide roots.
fn pine_old() -> Built {
    let main = Pine { seed: 171, h: 15.6, r: 0.50, y0: 4.5, tiers: 8, reach: 3.8, n: (9.0, 7.0), prof: |t| 0.42 + 0.58 * (1.0 - t).powf(0.8), slope: (-0.10, 0.02), droop: 0.40, irr: 0.46, wide: 1.05, lean: 0.10, bends: &[(4.0, 2.9, 0.35)], gaps: &[(0.24, 0.34, 0.0, 9.0, 0.34), (0.40, 0.80, 2.6, 0.95, 0.30)], bark: [150, 120, 100], dark: [38, 82, 74], mid: [0, 83, 64], lite: [0, 101, 60], cut: 0.72, snag: 1.5, root: 1.7, far: 6, body: 0.20, ..PINE };
    let top = Pine { h: 14.3, r: 0.36, y0: 10.0, tiers: 6, reach: 1.95, n: (7.0, 5.0), prof: |t| 0.24 + 0.76 * (1.0 - t), irr: 0.2, foot: 8.8, cut: 1.0, lean_h: 15.6, bends: &[(4.0, 2.9, 0.35), (8.8, 0.5, 0.85)], gaps: &[], snag: 0.0, far: 4, ..main }; let top = top.build(5.0); join(main.build(6.0), top)
}
fn pine_snow_a() -> Built { Pine { seed: 143, h: 10.4, r: 0.27, y0: 1.8, tiers: 10, reach: 3.0, n: (9.0, 5.0), prof: |t| 0.17 + 0.83 * (1.0 - t).powf(0.9), slope: (-0.24, -0.08), droop: 0.40, irr: 0.12, wide: 1.06, bark: [140, 116, 104], dark: [42, 82, 88], mid: [55, 109, 100], lite: [95, 146, 125], snow: true, ..PINE }.build(4.8) }
fn pine_snow_b() -> Built { Pine { seed: 157, h: 7.2, r: 0.25, y0: 1.15, tiers: 6, reach: 2.95, n: (10.0, 6.0), prof: |t| 0.21 + 0.79 * (1.0 - t * t * 0.55 - t * 0.45), slope: (-0.06, 0.06), droop: 0.46, irr: 0.32, wide: 1.08, lean: 0.12, bends: &[(2.8, 3.4, 0.30)], gaps: &[(0.35, 0.65, 2.6, 0.7, 0.3)], bark: [140, 116, 104], dark: [44, 86, 88], mid: [60, 114, 100], lite: [101, 152, 123], snow: true, far: 6, ..PINE }.build(3.6) }
fn pine_snow_young() -> Built { Pine { seed: 149, h: 3.5, r: 0.09, y0: 0.32, tiers: 6, reach: 1.35, n: (8.0, 5.0), prof: |t| 0.18 + 0.82 * (1.0 - t).powf(0.85), slope: (-0.10, 0.14), droop: 0.40, irr: 0.15, wide: 1.2, lean: 0.09, bark: [140, 116, 104], dark: [48, 90, 88], mid: [63, 120, 102], lite: [104, 156, 125], snow: true, far: 6, ..PINE }.build(2.2) }

// ---------------------------------------------------------------- upland pine

/// Bare stems that turn from grey plates to warm orange, carrying a few flat cloud-shaped clumps of needles on visible limbs.
/// `stems`: control points and base radius, the first is the trunk. `clumps`: (stem, where its limb leaves 0..1, centre, radius, thickness).
struct Upland { seed: u64, h: f32, stems: &'static [(&'static [[f32; 3]], f32)], clumps: &'static [(usize, f32, [f32; 3], f32, f32)], orange: (f32, f32), snags: &'static [(f32, f32, f32)] }
struct Clump { c: Vec3, r: f32, th: f32, ph: f32 }
impl Clump {
    /// Lobed outline.
    fn rad(&self, a: f32) -> f32 { self.r * (0.92 + 0.13 * (a * 2.0 + self.ph).sin() + 0.10 * (a * 3.0 - self.ph * 1.7).sin()) }
    /// 0 at the underside, 1 on top.
    fn up(&self, y: f32) -> f32 { saturate((y - self.c.y) / self.th + 0.45) }
}
impl Upland {
    /// A fork starts inside the trunk, a little below the point where it shows.
    fn stem(&self, i: usize) -> Vec<Vec3> { let mut c: Vec<Vec3> = self.stems[i].0.iter().map(|c| Vec3::from(*c)).collect(); if i > 0 { let p = self.stem(0); let k = p.iter().position(|q| q.y > c[0].y).unwrap_or(20); c[0] = p[k]; c.insert(0, p[k.saturating_sub(5)]) } spline(&c, 41) }
    fn radius(&self, i: usize, t: f32) -> f32 { self.stems[i].1 * (1.0 - 0.66 * saturate(t)) }
    fn wind(&self, p: Vec3, s: f32) -> u8 { let h = saturate(p.y / self.h); (95.0 * h * h + 70.0 * s * h).min(210.0) as u8 }
    fn tint(&self, k: f32) -> Rgb { let (d, m, l) = ([40, 88, 71], [0, 99, 58], [12, 117, 52]); if k < 0.5 { mix_rgb(d, m, k * 2.0) } else { mix_rgb(m, l, k * 2.0 - 1.0) } }
    fn bark(&self, moss: f32) -> impl Fn(f32, f32, Vec3, Vec3) -> Rgb + '_ { let lo = bark_col([128, 104, 90], moss, 2.0); let hi = bark_col([224, 134, 78], 0.0, 0.0); move |t, a, p, n| mix_rgb(lo(t, a, p, n), hi(t, a, p, n), smoothstep(self.orange.0, self.orange.1, p.y + 0.5 * (a * 2.0 + p.y).sin())) }
    fn wood(&self, m: MeshData) -> MeshData { m.map(|v| { let p = v.p(); v.wind = self.wind(p, 0.0); v.col[3] = (255.0 * (0.70 + 0.30 * saturate((p.y + 0.1) / 0.7))) as u8 }) }
    fn clump(&self, i: usize) -> Clump { let c = &self.clumps[i]; Clump { c: c.2.into(), r: c.3, th: c.4, ph: self.seed as f32 * 0.7 + i as f32 * 2.1 } }
    /// Limb from the stem out and up into clump `i`.
    fn arm(&self, i: usize) -> (Vec<Vec3>, f32) { let q = &self.clumps[i]; let o = along(&self.stem(q.0), q.1); let c = Vec3::from(q.2) - Vec3::Y * q.4 * 0.12; let d = c - o; let out = d.with_y(0.0); (spline(&[o, o + out * 0.45 + Vec3::Y * d.y * 0.22, o + out * 0.80 + Vec3::Y * d.y * 0.62, c], 13), self.radius(q.0, q.1) * (0.40 + 0.10 * q.3).min(0.78)) }
    fn stems(&self, segs: u32, rings: usize, arm: (u32, usize), twigs: bool) -> MeshData {
        let mut m = MeshData::new(); let ph = self.seed as f32; let re = |p: &[Vec3], n: usize| -> Vec<Vec3> { (0..n).map(|k| along(p, k as f32 / (n - 1) as f32)).collect() };
        for i in 0..self.stems.len() { let p = self.stem(i); let first = i == 0; let n = if first { rings } else { (rings * 2 / 3).max(2) }; let path = re(&p, n); let s = if first { segs } else { segs.saturating_sub(2).max(3) }; let ys: Vec<f32> = path.iter().map(|p| p.y).collect(); let fat = if segs == 3 { 1.2 } else { 1.0 };
            m.append(&self.wood(limb(&path, s, |t, a| { let y = ys[(t * (n - 1) as f32).round() as usize]; self.radius(i, t) * fat * if first { flare(y, a, self.stems[0].1 * 2.4, 1.0, 5.0, ph) } else { 1.0 + 0.15 * (-t * 9.0).exp() } * (1.0 + 0.05 * (a * 3.0 + y * 1.1 + ph).sin()) }, self.bark(if first { 0.5 } else { 0.0 }), |_| 0.0))); }
        if arm.0 == 0 { return m }
        for i in 0..self.clumps.len() { if self.clumps[i].1 >= 1.0 && !twigs { continue } let c = self.clump(i); let (p, r) = self.arm(i); if self.clumps[i].1 < 1.0 { m.append(&self.wood(limb(&re(&p, arm.1), arm.0, |t, _| r * (1.0 - 0.62 * t) * (1.0 + 0.5 * (-t * 8.0).exp()), self.bark(0.0), |_| 0.0))); }
            if twigs { let from = if self.clumps[i].1 >= 1.0 { let q = self.stem(self.clumps[i].0); let y = c.c.y - c.th * 0.62; q[q.iter().position(|p| p.y > y).unwrap_or(q.len() - 1)] } else { along(&p, 0.62) }; for k in 0..4 { let a = c.ph + k as f32 * TAU / 4.0; let e = c.c + hdir(a) * c.rad(a) * 0.62 + Vec3::Y * c.th * 0.02; let mid = from.lerp(e, 0.5) + Vec3::Y * 0.10 * (e.y - from.y) - Vec3::Y * 0.05; m.append(&self.wood(limb(&[from, mid, e], 3, |t, _| r.min(0.09) * 0.55 * (1.0 - 0.75 * t), self.bark(0.0), |_| 0.0))); } } }
        if segs > 5 { for (t, a, l) in self.snags { let p = self.stem(0); let o = along(&p, *t); let d = hdir(*a); m.append(&self.wood(limb(&[o, o + d * l * 0.5 + Vec3::Y * l * 0.10, o + d * *l - Vec3::Y * l * 0.02], 4, |t, _| self.stems[0].1 * 0.20 * (1.0 - 0.7 * t), bark_col([176, 156, 138], 0.0, 0.0), |_| 0.0))); } }
        m
    }
    /// One needle spray of a clump; tone follows the height inside the clump, so tops are sunny and undersides cool.
    fn spray(&self, c: &Clump, b: &Bough, n: usize, hw: f32, cols: u32) -> MeshData {
        strip(&b.path(0.0, 1.0, n), b.side(), cols, |t| hw * (0.95 - 0.40 * t.powf(1.6)), |t| hw * (0.42 + 0.16 * t), Mat::Needles, |t, e, p, nn, v| { let q = (p - c.c) / c.r; let u = c.up(p.y); let k = saturate(0.02 + 0.66 * u + 0.24 * t * u.sqrt() + 0.10 * e.abs() + b.jit * 0.18); let g = self.tint(k);
            v.col = [g[0], g[1], g[2], (255.0 * lerp(0.56, 1.0, saturate(u * 0.8 + t * 0.35))) as u8]; v.set_n(q.with_y(0.0) * 0.75 + Vec3::Y * lerp(0.15, 1.05, u) + nn * 0.45); v.wind = self.wind(p, saturate(q.with_y(0.0).length())); })
    }
    /// Domed puffs: a middle one and a ring following the lobes, each a rosette of sprays with its own height.
    fn puffs(&self, i: usize, ring: usize, up: usize, under: usize, n: usize, cols: u32, fat: f32) -> MeshData {
        let c = self.clump(i); let mut r = Rng::new(self.seed * 31 + i as u64); let mut m = MeshData::new();
        for k in 0..=ring { let a = c.ph + k as f32 * TAU / ring.max(1) as f32 + r.range(-0.25, 0.25); let ra = c.rad(a); let mid = k == ring; let pr = if mid { c.r * if ring == 0 { 0.98 } else { 0.62 } } else { ra * r.range(0.46, 0.58) }; let o = if mid { c.c + Vec3::Y * c.th * 0.20 } else { c.c + hdir(a) * (ra - pr) + Vec3::Y * c.th * r.range(-0.22, 0.10) }; let dome = c.th * r.range(0.42, 0.56); let ph = r.f() * TAU;
            for j in 0..up { let a = ph + (j as f32 + r.range(-0.2, 0.2)) / up as f32 * TAU; let len = pr * r.range(0.92, 1.12); let b = Bough { o: o + Vec3::Y * dome * 0.62, d: hdir(a), len, slope: 0.62 * dome / len, droop: 2.1 * dome / len, tier: 0.5, jit: r.f() - 0.5 }; m.append(&self.spray(&c, &b, n, len * 0.50 * fat, cols)); }
            for j in 0..under { let a = ph + 0.5 + (j as f32 + r.range(-0.2, 0.2)) / under as f32 * TAU; let len = pr * 0.98; let b = Bough { o: o + Vec3::Y * dome * 0.10, d: hdir(a), len, slope: -0.05, droop: r.range(0.5, 1.5) * dome / len, tier: 0.0, jit: r.f() - 0.6 }; m.append(&self.spray(&c, &b, n.min(3), len * 0.56 * fat, cols)); } }
        m
    }
    /// Solid dome in the lobed outline: ragged rim, high shoulder, rounded top. `k` = size against the clump, `tone` = (rim, top).
    fn dome(&self, i: usize, n: usize, k: f32, full: bool, tone: (f32, f32)) -> MeshData {
        let c = self.clump(i); let mut m = MeshData::new(); let mut put = |p: Vec3, t: f32, ao: f32, nn: Vec3| { let g = self.tint(t); let q = p - c.c; let mut v = Vertex::new(p, nn, SOLID + vec2(q.x, q.z) / c.r * 0.012); v.mat = Mat::Leaves as u8; v.col = [g[0], g[1], g[2], (255.0 * ao) as u8]; v.wind = self.wind(p, saturate(q.with_y(0.0).length() / c.r)); m.verts.push(v) };
        let w = n as u32; let row = |o: f32, r: (f32, f32), y: (f32, f32), t: f32, ao: f32, lift: f32, put: &mut dyn FnMut(Vec3, f32, f32, Vec3)| for s in 0..n { let a = c.ph + (s as f32 + o) / n as f32 * TAU; let d = hdir(a); let odd = s % 2 == 1; put(c.c + d * c.rad(a) * k * if odd { r.1 } else { r.0 } + Vec3::Y * c.th * k * if odd { y.1 } else { y.0 }, t, ao, d + Vec3::Y * lift) };
        row(0.0, (0.98, 0.80), (-0.22, -0.40), tone.0, 0.72, 0.0, &mut put); row(0.5, (0.92, 1.0), (0.14, 0.04), lerp(tone.0, tone.1, 0.6), 0.9, 0.55, &mut put);
        if full { row(0.0, (0.52, 0.62), (0.46, 0.38), tone.1, 1.0, 1.6, &mut put) } put(c.c + Vec3::Y * c.th * k * 0.52, tone.1 + 0.06, 1.0, Vec3::Y);
        let rows = if full { 3 } else { 2 }; let tip = rows * w; for q in 0..rows - 1 { for s in 0..w { let e = (s + 1) % w; let (a, b, o, p) = (q * w + s, q * w + e, (q + 1) * w + s, (q + 1) * w + e); if q == 0 { m.idx.extend([a, o, b, b, o, p]) } else { m.idx.extend([a, p, b, a, o, p]) } } } for s in 0..w { m.idx.extend([tip - w + s, tip, tip - w + (s + 1) % w]) }
        if full { let g = self.tint(0.0); let mut v = m.verts[0]; let p = c.c - Vec3::Y * c.th * k * 0.24; v.pos = p.into(); v.set_n(vec3(0.0, -0.5, 0.0)); v.col = [g[0], g[1], g[2], 150]; m.verts.push(v); for s in 0..w { m.idx.extend([s, (s + 1) % w, tip + 1]) } }
        m
    }
    /// The limb of a side clump in the last LOD: one upright two-sided ribbon, 2 triangles.
    fn twig(&self, i: usize) -> MeshData {
        let mut m = MeshData::new(); if self.clumps[i].1 >= 1.0 { return m } let (p, r) = self.arm(i); let r = r.max(0.07); let c = [128, 70, 46];
        for (q, w) in [(p[0], r), (p[p.len() - 1], r * 0.7)] { for sg in [-1.0f32, 1.0] { let mut v = Vertex::new(q + Vec3::Y * w * sg, (q - self.clump(i).c).cross(Vec3::Y).normalize_or(Vec3::X) * 0.3 + Vec3::Y * 0.6, SOLID); v.mat = Mat::Leaves as u8; v.col = [c[0], c[1], c[2], 190]; v.wind = self.wind(q, 0.0); m.verts.push(v) } } m.idx = vec![0, 1, 2, 2, 1, 3]; m
    }
    fn build(&self, ring: usize, shape_h: f32) -> Built {
        let n = self.clumps.len(); let mut l: Vec<MeshData> = vec![self.stems(11, 18, (6, 6), true), self.stems(7, 9, (4, 4), false), self.stems(5, 6, (3, 3), false), self.stems(3, 4, (0, 0), false)];
        // every LOD has the same solid dome inside, so a clump never thins out; the sprays only fray its edge
        for i in 0..n { let big = self.clumps[i].3 > 1.7; let ring = if big { ring + 1 } else { ring };
            l[0].append(&self.puffs(i, ring, 7, 5, 4, 2, 1.0)).append(&self.dome(i, 8, 0.50, true, (0.04, 0.16))); l[1].append(&self.puffs(i, if big { 4 } else { 3 }, 6, 3, 3, 1, 1.35)).append(&self.dome(i, 7, 0.68, true, (0.05, 0.26)));
            l[2].append(&self.puffs(i, 0, 5, 0, 3, 1, 1.1)).append(&self.dome(i, if self.clumps[i].3 > 1.7 { 6 } else { 5 }, 0.98, true, (0.06, 0.40))); l[3].append(&self.dome(i, if self.clumps[i].3 > 1.7 { 5 } else { 4 }, 1.04, false, (0.06, 0.46))).append(&self.twig(i)); }
        let p = self.stem(0); let at = |y: f32| { let i = p.windows(2).position(|q| q[1].y >= y).unwrap_or(p.len() - 2); p[i].lerp(p[i + 1], saturate((y - p[i].y) / (p[i + 1].y - p[i].y).max(1e-3))) }; finish(l, stack(&at, &|y| self.radius(0, y / p[40].y) * 1.12 + 0.03, shape_h, 3))
    }
}
fn pine_c() -> Built { Upland { seed: 131, h: 11.2, orange: (1.8, 4.6), snags: &[(0.36, 2.9, 0.8), (0.47, 5.6, 0.6)], stems: &[(&[[-0.15, -0.45, 0.0], [0.0, 0.6, 0.0], [0.22, 2.6, 0.1], [0.72, 5.0, 0.05], [1.55, 7.4, -0.15], [2.0, 9.9, -0.1]], 0.27), (&[[0.60, 4.5, 0.05], [0.15, 6.0, 0.35], [-0.62, 7.4, 0.70], [-0.90, 8.8, 0.85]], 0.155)],
    clumps: &[(0, 1.0, [1.9, 10.0, -0.1], 2.35, 2.3), (1, 1.0, [-0.75, 9.1, 0.7], 1.75, 1.7), (0, 0.72, [3.75, 7.9, -0.9], 1.35, 1.2), (1, 0.50, [-2.5, 6.8, 0.1], 1.05, 0.95), (0, 0.55, [2.2, 5.9, 1.3], 0.92, 0.8)] }.build(4, 6.0) }
fn pine_c_young() -> Built { Upland { seed: 137, h: 5.6, orange: (0.9, 2.4), snags: &[(0.42, 1.0, 0.35)], stems: &[(&[[-0.06, -0.45, 0.0], [0.0, 0.5, 0.0], [0.16, 1.7, 0.05], [0.30, 3.0, -0.05], [0.62, 4.4, 0.0]], 0.13)],
    clumps: &[(0, 1.0, [0.65, 4.55, 0.0], 1.30, 1.6), (0, 0.66, [-0.45, 3.65, -0.5], 0.88, 0.95), (0, 0.56, [1.45, 3.05, 0.5], 0.60, 0.6)] }.build(4, 2.8) }
fn pine_c_old() -> Built { Upland { seed: 139, h: 14.4, orange: (2.6, 6.0), snags: &[(0.30, 0.3, 1.3), (0.44, 5.0, 1.0), (0.62, 1.4, 1.1)], stems: &[(&[[-0.2, -0.45, 0.0], [0.0, 0.6, 0.0], [0.05, 2.6, 0.15], [0.65, 5.2, 0.4], [1.8, 7.8, 0.3], [2.5, 10.3, -0.2], [2.35, 12.6, -0.5]], 0.42), (&[[0.35, 4.2, 0.30], [-0.75, 6.3, 0.0], [-2.1, 8.0, -0.4], [-2.7, 9.9, -0.5]], 0.24)],
    clumps: &[(0, 1.0, [2.3, 12.6, -0.5], 2.90, 2.6), (0, 0.80, [4.7, 11.0, 0.5], 1.90, 1.7), (1, 1.0, [-2.7, 10.1, -0.5], 2.25, 2.0), (1, 0.55, [-4.4, 7.7, 0.4], 1.15, 1.0), (0, 0.60, [3.3, 7.7, -1.9], 1.35, 1.2), (0, 0.72, [0.4, 10.9, 1.3], 1.35, 1.3)] }.build(4, 6.5) }

// ---------------------------------------------------------------- palms

/// One stem: control points of the trunk, radius, number of fronds, frond length.
struct Palm { seed: u64, ctrl: &'static [[f32; 3]], r: f32, fronds: usize, len: f32, nuts: usize, old: usize, /** how much the fronds stand up */ rise: f32 }
struct Frond { o: Vec3, d: Vec3, e0: f32, bend: f32, len: f32, roll: f32, old: f32, jit: f32 }
impl Frond {
    fn path(&self, n: usize) -> Vec<Vec3> { let k = (n - 1) * 4; let mut p = self.o; let mut o = vec![p]; for i in 0..k { let s = (i as f32 + 0.5) / k as f32; let e = (self.e0 - self.bend * s.powf(1.35)).max(-1.48); p += (self.d * e.cos() + Vec3::Y * e.sin()) * self.len / k as f32; if (i + 1) % 4 == 0 { o.push(p) } } o }
}
/// (leaflets per side, triangles per leaflet, path points, midrib segments)
type FrondLod = (usize, u32, usize, u32);
impl Palm {
    fn top(&self) -> Vec3 { self.ctrl[self.ctrl.len() - 1].into() }
    fn wind(&self, p: Vec3, s: f32) -> u8 { let h = saturate(p.y / self.top().y) * (self.top().y / 4.0).min(1.0).sqrt(); (92.0 * h * h + 105.0 * s * s).min(225.0) as u8 }
    fn curve(&self) -> Vec<Vec3> { spline(&self.ctrl.iter().map(|c| Vec3::from(*c)).collect::<Vec<_>>(), 65) }
    fn radius(&self, y: f32) -> f32 { let t = saturate(y / self.top().y); self.r * (1.0 - 0.34 * t) + self.r * 0.95 * (-(y + 0.1).max(0.0) * 2.6).exp() }
    fn trunk(&self, steps: usize, segs: u32) -> MeshData {
        let c = self.curve(); let ringed = steps > 6; let n = if ringed { steps * 2 } else { steps }; let mut r = Rng::new(self.seed); let j: Vec<f32> = (0..n + 2).map(|_| r.range(-1.0, 1.0)).collect();
        // collars: each step swells toward its upper lip, then drops back to the next groove
        let tv: Vec<f32> = (0..n).map(|i| if ringed { ((i / 2) as f32 + if i % 2 == 0 { 0.0 } else { 0.80 }) / (steps as f32 - 0.2) } else { i as f32 / (n - 1) as f32 }).collect(); let path: Vec<Vec3> = tv.iter().map(|t| along(&c, t.powf(1.06))).collect();
        let at = |t: f32| (t * (n - 1) as f32).round() as usize; let ph = self.seed as f32; let path2 = path.clone();
        limb(&path, segs, |t, a| { let i = at(t); let y = path2[i].y; let lip = if !ringed { if segs == 3 { 0.88 } else { 1.02 } } else if i % 2 == 0 { 0.93 } else { 1.10 + 0.03 * j[i / 2] }; self.radius(y) * lip * (1.0 + 0.035 * (a * 3.0 + ph + (i / 2) as f32 * 1.9).sin()) },
            |t, a, p, _| { let i = at(t); let k = if !ringed { 0.92 } else if i % 2 == 0 { 0.62 } else { 1.05 + 0.06 * j[i / 2] }; let c = mix_rgb([188, 158, 124], [164, 146, 124], 0.5 + 0.5 * (a + ph).sin()); let c = mul_rgb(c, k * (0.86 + 0.14 * saturate(p.y / 1.2))); mix_rgb(c, [128, 122, 78], 0.35 * smoothstep(0.8, 0.0, p.y)) }, |_| 0.0)
            .map(|v| { let p = v.p(); v.wind = self.wind(p, 0.0); let top = self.top().y; v.col[3] = (255.0 * lerp(1.0, 0.68, smoothstep(top - 1.3, top - 0.1, p.y)) * (0.70 + 0.30 * saturate((p.y + 0.1) / 0.6))) as u8 })
    }
    /// Old leaf bases and fibre wrapped round the head of the trunk, plus coconuts.
    fn head(&self, boots: usize, nuts: usize, seg: u32) -> MeshData {
        let mut r = Rng::new(self.seed + 3); let mut m = MeshData::new(); let t = self.top(); let rr = self.radius(t.y); let c = self.curve(); let low = along(&c, 0.915);
        let w = |p: Vec3| self.wind(p, 0.0) as f32; let fib = |_: f32, a: f32, p: Vec3, _: Vec3| mix_rgb([122, 88, 56], [168, 130, 84], saturate(0.5 + 0.5 * (a * 7.0 + p.y * 5.0).sin()) * 0.7);
        m.append(&limb(&[low, low.lerp(t, 0.35), low.lerp(t, 0.8), t + Vec3::Y * 0.10], seg, |t, _| rr * [1.05, 1.55, 1.72, 0.9][(t * 3.0).round() as usize], fib, |_| w(t)));
        for i in 0..boots { let a = i as f32 * 2.39996 + r.range(-0.2, 0.2); let h = i as f32 / boots as f32; let d = hdir(a); let o = low.lerp(t, 0.1 + 0.75 * h) + d * rr * 1.1; let l = r.range(0.26, 0.42);
            m.append(&limb(&[o - Vec3::Y * 0.12, o + d * 0.05 + Vec3::Y * l * 0.45, o + d * (0.10 + 0.10 * h) + Vec3::Y * l], 4, |t, a| (0.095 - 0.045 * t) * (0.65 + 0.35 * (a * 2.0).cos().abs()), |t, _, _, _| mix_rgb([120, 88, 54], [190, 158, 104], t), |_| w(t))); }
        for i in 0..nuts { let a = i as f32 / nuts as f32 * TAU + r.range(-0.3, 0.3); let p = t + hdir(a) * rr * r.range(1.9, 2.3) - Vec3::Y * r.range(0.02, 0.26); let k = r.range(0.125, 0.15); let g = r.f(); let c = mix_rgb([112, 74, 44], [128, 142, 58], g * g);
            m.append(&sphere(k, 8).scaled(vec3(0.95, 1.12, 0.95)).paint(Mat::Flat, c).at(p).map(|v| { let q = (v.p() - p) / k; let c = mul_rgb([v.col[0], v.col[1], v.col[2]], 0.86 + 0.22 * q.y); v.col = [c[0], c[1], c[2], (200.0 + 40.0 * q.y) as u8]; v.wind = w(t) as u8 })); }
        m
    }
    fn fronds(&self, n: usize, old: usize) -> Vec<Frond> {
        let mut r = Rng::new(self.seed + 7); let t = self.top() + Vec3::Y * 0.02; let ph = r.f() * TAU; let mut o = vec![];
        for i in 0..n { let k = i as f32 / (n - 1) as f32; let a = ph + i as f32 * 2.39996 + r.range(-0.16, 0.16); let d = hdir(a); o.push(Frond { o: t + d * 0.11 + Vec3::Y * 0.10 * (1.0 - k), d, e0: lerp(1.22, 0.10 + self.rise, k.powf(0.72)) + r.range(-0.08, 0.08), bend: lerp(1.35, 1.55, k) * (1.0 - 0.36 * self.rise) * r.range(0.92, 1.1), len: self.len * r.range(0.9, 1.08) * lerp(0.84, 1.0, (k * 3.0).min(1.0)), roll: r.range(-0.28, 0.28), old: 0.0, jit: r.f() - 0.5 }) }
        for i in 0..old { let a = ph + 0.7 + i as f32 * TAU / old as f32 * 0.93 + r.range(-0.3, 0.3); let d = hdir(a); o.push(Frond { o: t + d * 0.15 - Vec3::Y * 0.14, d, e0: -0.35 + r.range(-0.2, 0.1), bend: 1.1, len: self.len * r.range(0.55, 0.72), roll: r.range(-0.4, 0.4), old: r.range(0.75, 1.0), jit: r.f() - 0.5 }) }
        o
    }
    fn frond(&self, f: &Frond, q: FrondLod) -> MeshData {
        let (n, tris, pts, rib) = q; let path = f.path(pts); let mut m = MeshData::new(); let side0 = f.d.cross(Vec3::Y); let tan = |s: f32| (along(&path, (s + 0.06).min(1.0)) - along(&path, (s - 0.06).max(0.0))).normalize();
        let (dark, mid, lite) = (mix_rgb([48, 104, 66], [128, 92, 48], f.old), mix_rgb([102, 158, 72], [170, 130, 72], f.old), mix_rgb([164, 198, 92], [206, 170, 102], f.old)); let hw = self.len * lerp(0.205, 0.15, f.old);
        let sp = 0.93 / n as f32; let mut r = Rng::new((f.jit * 1e6) as i64 as u64 ^ self.seed);
        for i in 0..n { for sg in [-1.0f32, 1.0] {
            let s = if tris > 1 { 0.075 } else { 0.02 } + sp * (i as f32 + if sg > 0.0 { 0.35 } else { 0.0 }); let t = tan(s); let side = Quat::from_axis_angle(t, f.roll * s) * (side0 - t * side0.dot(t)).normalize(); let up = { let u = side.cross(t); if u.y < 0.0 && f.old < 0.5 { -u } else { u } };
            // leaflet length: quick rise, long belly, narrow tip; they sweep forward and hang more toward the end of the frond
            let l = hw * (0.34 + 0.66 * (s * 4.2).min(1.0)) * (1.0 - 0.62 * smoothstep(0.55, 1.05, s)) * r.range(0.90, 1.08); let fw = lerp(0.45, 1.15, s); let lift = lerp(0.42, -0.10, s) * (1.0 - f.old); let dir = (side * sg + t * fw + up * lift).normalize(); let sag = l * lerp(0.16, 0.42, s) * (1.0 + f.old * 0.6);
            let a = along(&path, s); let wd = sp * self.len * if tris > 2 { 1.05 } else if n < 4 { 1.3 } else { 1.1 }; let b = along(&path, (s + wd / f.len).min(1.0)); let k0 = saturate(0.24 + 0.40 * s + f.jit * 0.25); let base = m.verts.len() as u32;
            let mut put = |p: Vec3, k: f32, e: f32, uv: Vec2| { let c = if k < 0.5 { mix_rgb(dark, mid, k * 2.0) } else { mix_rgb(mid, lite, k * 2.0 - 1.0) }; let mut v = Vertex::new(p, up * 0.8 + side * sg * 0.35 + Vec3::Y * 0.35 + f.d * 0.3, SOLID + uv * 0.07); v.mat = Mat::Leaves as u8; v.col = [c[0], c[1], c[2], (255.0 * lerp(0.52, 1.0, saturate(s * 1.6 + e * 0.25)) * (1.0 - 0.12 * f.old)) as u8]; v.wind = self.wind(self.top(), saturate(s * 0.9 + e * 0.12)); m.verts.push(v) };
            put(a, k0, 0.0, vec2(-1.0, 0.0)); put(b, k0 + 0.03, 0.0, vec2(1.0, 0.0));
            if tris > 2 { let c = a.lerp(b, 0.5) + dir * l * 0.52 - Vec3::Y * sag * 0.27; let w = (b - a) * 0.40; put(c - w, k0 + 0.18, 0.5, vec2(-0.8, 0.5)); put(c + w, k0 + 0.22, 0.5, vec2(0.8, 0.5)); put(a.lerp(b, 0.5) + dir * l - Vec3::Y * sag, k0 + 0.42, 1.0, vec2(0.0, 1.0)); m.idx.extend([base, base + 1, base + 2, base + 2, base + 1, base + 3, base + 2, base + 3, base + 4]); }
            else if tris == 2 { let c = a.lerp(b, 0.5) + dir * l - Vec3::Y * sag; put(c, k0 + 0.4, 1.0, vec2(0.0, 1.0)); put(b.lerp(c, 0.55) + t * wd * 0.12 - Vec3::Y * sag * 0.05, k0 + 0.2, 0.5, vec2(0.6, 0.5)); m.idx.extend([base, base + 1, base + 3, base, base + 3, base + 2]); }
            else { put(a.lerp(b, 0.7) + dir * l * 1.28 - Vec3::Y * sag, k0 + 0.27, 1.0, vec2(0.0, 1.0)); m.idx.extend([base, base + 1, base + 2]); } } }
        if rib > 0 { let rc = mix_rgb([170, 176, 92], [168, 130, 80], f.old); let p = if pts > 5 { path.clone() } else { vec![path[0], along(&path, 0.4), along(&path, 0.8)] }; m.append(&limb(&p, rib, |t, _| self.r * 0.19 * (1.0 - 0.88 * t), |t, _, _, _| mix_rgb(mul_rgb(rc, 0.78), rc, t * 2.0), |t| self.wind(self.top(), t * 0.9) as f32).map(|v| { v.mat = Mat::Flat as u8; v.col[3] = 215 })); }
        m
    }
}
fn palm(stems: &[Palm], shape_h: f32) -> Built {
    let k = stems.len(); let mut lods: Vec<MeshData> = (0..4).map(|_| MeshData::new()).collect(); let mut shapes = vec![];
    for p in stems { let y = p.top().y; let (n0, n1) = if k == 1 { (24, 12) } else { (16, 8) };
        lods[0].append(&p.trunk(((y * 3.4) as usize).max(7), 10)).append(&p.head(if k == 1 { 14 } else { 8 }, p.nuts, 9)); for f in p.fronds(p.fronds, p.old) { lods[0].append(&p.frond(&f, (n0, 3, 9, 3))); }
        lods[1].append(&p.trunk(((y * 1.5) as usize).max(8), 6)).append(&p.head(0, p.nuts.min(3), 5)); for f in p.fronds(p.fronds, p.old.min(3)) { lods[1].append(&p.frond(&f, (n1, 2, 6, 0))); }
        // the far LODs keep every frond and only lose leaflets, so the crown outline stays put
        lods[2].append(&p.trunk(5, 4)); for f in p.fronds(p.fronds, p.old.min(2)) { lods[2].append(&p.frond(&f, (if k == 1 { 8 } else { 6 }, 1, 5, 0))); }
        lods[3].append(&p.trunk(if k == 1 { 3 } else { 2 }, 3)); for mut f in p.fronds(p.fronds, p.old.min(1)) { f.old = f.old.max(if p.old > 0 { 0.24 } else { 0.0 }); lods[3].append(&p.frond(&f, (if k == 1 { 3 } else { 2 }, 1, 4, 0))); }
        let c = p.curve(); let at = |y: f32| { let i = c.windows(2).position(|q| q[1].y >= y).unwrap_or(c.len() - 2); c[i].lerp(c[i + 1], saturate((y - c[i].y) / (c[i + 1].y - c[i].y).max(1e-3))) }; shapes.extend(stack(&at, &|y| p.radius(y) * 1.12 + 0.03, shape_h.min(y - 0.2).max(0.5), if k == 1 { 4 } else { 3 })); }
    finish(lods, shapes)
}
fn palm_a() -> Built { palm(&[Palm { seed: 201, ctrl: &[[-0.12, -0.45, 0.0], [0.10, 0.6, 0.02], [0.62, 2.4, 0.08], [1.10, 4.4, 0.10], [1.38, 6.3, 0.05], [1.46, 7.6, 0.0]], r: 0.20, fronds: 16, len: 3.1, nuts: 5, old: 4, rise: 0.0 }], 7.4) }
fn palm_b() -> Built { palm(&[Palm { seed: 219, ctrl: &[[0.10, -0.45, 0.06], [0.24, 0.5, 0.10], [0.66, 1.9, 0.22], [1.02, 3.5, 0.30], [1.16, 4.9, 0.30]], r: 0.20, fronds: 13, len: 2.5, nuts: 4, old: 3, rise: 0.0 }, Palm { seed: 233, ctrl: &[[-0.10, -0.45, -0.08], [-0.26, 0.4, -0.14], [-0.62, 1.4, -0.34], [-0.78, 2.5, -0.44], [-0.74, 3.4, -0.46]], r: 0.17, fronds: 10, len: 2.1, nuts: 3, old: 2, rise: 0.0 }], 4.8) }

/// About 3 m: a shuttlecock of standing fronds on a stub of trunk.
fn palm_young() -> Built { palm(&[Palm { seed: 241, ctrl: &[[0.0, -0.45, 0.0], [0.0, 0.05, 0.0], [0.05, 0.38, 0.0], [0.13, 0.74, 0.0]], r: 0.14, fronds: 13, len: 2.75, nuts: 0, old: 0, rise: 0.78 }], 0.7) }

// ---------------------------------------------------------------- dead tree

/// Turn the closed tip of a `limb` into a splintered break: ring heights jump, the centre sinks, exposed wood is pale.
fn snap(mut m: MeshData, segs: u32, dir: Vec3, r: f32, rng: &mut Rng) -> MeshData {
    let n = m.verts.len(); let e = n - 1 - (segs as usize + 1); let mut first = Vec3::ZERO; for s in 0..=segs as usize { let v = &mut m.verts[e + s]; if s == segs as usize { v.pos = first.into(); continue } let k = if s % 2 == 0 { rng.range(1.6, 3.8) * (0.62 + 0.38 * (s as f32 / segs as f32 * TAU).cos()) } else { rng.range(-0.6, 0.4) }; v.pos = (v.p() + dir * r * k).into(); if s == 0 { first = v.p() } let c = mix_rgb([v.col[0], v.col[1], v.col[2]], [206, 178, 138], 0.55); v.col[..3].copy_from_slice(&c); }
    let v = &mut m.verts[n - 1]; v.pos = (v.p() - dir * r * 1.6).into(); v.col = [150, 112, 82, 120]; m
}
/// `stems`: control points, radius, share of the radius lost at the end; the first is the trunk. `limbs`: (stem, fraction, azimuth, length, rise).
/// `hollow` = (azimuth, height) of the knot hole; the long split starts above it.
struct Dead { seed: u64, h: f32, r: f32, taper: f32, stems: &'static [(&'static [[f32; 3]], f32, f32)], limbs: &'static [(usize, f32, f32, f32, f32)], hollow: (f32, f32) }
/// path, radius, level 0..3, radius lost at the end
type Wood = (Vec<Vec3>, f32, u32, f32);
impl Dead {
fn axis(&self, i: usize) -> Vec<Vec3> { spline(&self.stems[i].0.iter().map(|c| Vec3::from(*c)).collect::<Vec<_>>(), 40) }
fn skeleton(&self) -> Vec<Wood> {
    let mut r = Rng::new(self.seed); let mut limbs: Vec<Wood> = (1..self.stems.len()).map(|i| (self.axis(i), self.stems[i].1, 0, self.stems[i].2)).collect(); let nl = self.limbs.len();
    // elbowed growth: long straight runs with sharp turns, rising at the ends
    fn grow(r: &mut Rng, o: Vec3, d: Vec3, l: f32, n: usize, kink: f32) -> Vec<Vec3> { let mut p = o; let mut d = d; let mut c = vec![o]; for i in 0..n { p += d * l / n as f32; c.push(p); let side = if i % 2 == 0 { 1.0 } else { -1.0 }; let q = Quat::from_axis_angle(Vec3::Y, side * kink * r.range(0.5, 1.1)); d = (q * d + Vec3::Y * r.range(-0.10, 0.34) + r.on_sphere() * 0.16).normalize() } c }
    for (i, &(st, t, a, l, up)) in self.limbs.iter().enumerate() {
        let ax = self.axis(st); let sr = self.stems[st].1; let o = along(&ax, t) + hdir(a) * sr * 0.22; let c = grow(&mut r, o, (hdir(a) + Vec3::Y * up).normalize(), l, 5, 0.62); let rr = self.r * lerp(0.42, 0.22, i as f32 / (nl - 1) as f32); let p = spline(&c, 12);
        for j in 0..3 { let s = [0.38, 0.60, 0.80][j]; let o = along(&p, s); let t = (along(&p, s + 0.08) - o).normalize(); let sg = if (i + j) % 2 == 0 { 1.0 } else { -1.0 }; let d = (Quat::from_rotation_y(sg * r.range(0.65, 1.15)) * t + Vec3::Y * r.range(0.05, 0.5)).normalize(); let l2 = l * r.range(0.32, 0.48); let r2 = rr * (1.0 - 0.72 * s) * 0.72; let c = grow(&mut r, o, d, l2, 3, 0.6); let q = spline(&c, 7);
            for h in 0..2 { let s = 0.45 + 0.32 * h as f32; let o = along(&q, s); let t = (along(&q, s + 0.1) - o).normalize(); let sg = if h == 0 { 1.0 } else { -1.0 }; let d = (Quat::from_rotation_y(sg * r.range(0.6, 1.2)) * t + Vec3::Y * r.range(0.0, 0.6)).normalize(); let l3 = l2 * r.range(0.4, 0.62); let c = grow(&mut r, o, d, l3, 2, 0.5); limbs.push((c, r2 * 0.5, 3, 0.62)); }
            limbs.push((q, r2, 2, 0.62)); }
        limbs.push((p, rr, 1, 0.70)); }
    limbs
}
fn wood(&self, k: &[Wood], trunk: (u32, usize), l0: (u32, usize), l1: (u32, usize), l2: (u32, usize), l3: (u32, usize)) -> MeshData {
    let mut rng = Rng::new(self.seed + 4); let ax = self.axis(0); let (ha, hy) = self.hollow; let ph = 1.7; let hollow = |y: f32, a: f32| { let da = pal_core::math::wrap_angle(a - ha) / 0.62; let dy = (y - hy) / 0.60; da * da + dy * dy * if dy > 0.0 { 0.75 } else { 1.4 } };
    let split = |y: f32, a: f32| { let da = pal_core::math::wrap_angle(a - ha - (y - 2.4) * 0.35); (-(da * da) / 0.030).exp() * smoothstep(1.8, 2.2, y) * smoothstep(4.8, 3.6, y) };
    let colour = move |_: f32, a: f32, p: Vec3, n: Vec3| { let g = fbm3(p * vec3(3.0, 0.8, 3.0), 2, 21); let c = mix_rgb([122, 110, 102], [192, 180, 164], saturate(0.45 + 0.5 * g + 0.25 * n.y + 0.06 * p.y)); let c = mix_rgb(c, [122, 98, 78], 0.55 * smoothstep(1.1, 0.0, p.y + 0.3 * (a * 2.0).sin())); mix_rgb(c, [122, 134, 72], 0.4 * smoothstep(0.9, 0.0, p.y) * saturate(0.5 + 0.7 * (a - 1.3).cos())) };
    let (ts, tn) = trunk; let y = |t: f32| lerp(ax[0].y, ax[39].y, t); let path: Vec<Vec3> = (0..tn).map(|i| along(&ax, i as f32 / (tn - 1) as f32)).collect(); let fine = ts > 9;
    let tr = |t: f32, a: f32| { let q = y(t); let tw = a * 3.0 + q * 1.5 + ph; let ridge = 0.13 * tw.sin() + 0.055 * (a * 7.0 + q * 3.1).sin(); let mut k = self.r * (1.0 - self.taper * saturate(q / ax[39].y).powf(0.85)) * flare(q, a, 1.05, 1.5, 5.0, ph) * (1.0 + ridge); if fine { let e = hollow(q, a); k *= 1.0 - 0.62 * smoothstep(1.05, 0.45, e) + 0.13 * (-(e - 1.35).powi(2) * 5.0).exp() - 0.34 * split(q, a) } k };
    let m = limb(&path, ts, &tr, |t, a, p, n| { let c = colour(t, a, p, n); if fine { let e = hollow(p.y, a); let c = mix_rgb(c, [88, 70, 60], smoothstep(1.0, 0.55, e)); mix_rgb(c, [84, 64, 54], 0.8 * split(p.y, a)) } else { c } }, |_| 0.0);
    let d = (ax[39] - ax[37]).normalize(); let mut m = if fine { snap(m, ts, d, tr(1.0, 0.0), &mut rng) } else { m };
    for (li, (p, r, lv, end)) in k.iter().enumerate() { if ts == 4 && li + 1 == k.len() { continue } let (s, n) = [l0, l1, l2, l3][*lv as usize]; let end = *end; if s == 0 { continue } let q: Vec<Vec3> = (0..n).map(|i| along(p, i as f32 / (n - 1) as f32)).collect(); let lv1 = *lv <= 1; let fat = if s == 3 && *lv < 3 { 1.15 } else { 1.0 };
        let b = limb(&q, s, |t, a| r * fat * (1.0 - end * t) * (1.0 + if lv1 { 0.30 } else { 0.35 } * (-t * 7.0).exp()) * (1.0 + if s > 5 { 0.10 * (a * 2.0 + t * 7.0).sin() } else { 0.0 }), colour, |_| 0.0); let d = (q[n - 1] - q[n - 2]).normalize(); m.append(&if s >= 4 { snap(b, s, d, r * (1.0 - end), &mut rng) } else { b }); }
    m.map(|v| { let p = v.p(); let h = saturate(p.y / self.h); let out = vec2(p.x - 0.4, p.z).length() / 3.0; v.wind = (60.0 * h * h + 50.0 * saturate(out) * h) as u8; let e = v.col[3] as f32 / 255.0; let a = (p.z).atan2(p.x - 0.2).rem_euclid(TAU); let cave = if fine && vec2(p.x - 0.2, p.z).length() < 0.6 { smoothstep(1.0, 0.4, hollow(p.y, a)) } else { 0.0 }; v.col[3] = (255.0 * e * (0.65 + 0.35 * saturate((p.y + 0.1) / 0.6)) * (1.0 - 0.5 * cave)) as u8 })
}
fn build(&self, shape_h: f32) -> Built {
    let k = self.skeleton(); let ax = self.axis(0); let at = |y: f32| { let i = ax.windows(2).position(|q| q[1].y >= y).unwrap_or(ax.len() - 2); ax[i].lerp(ax[i + 1], saturate((y - ax[i].y) / (ax[i + 1].y - ax[i].y).max(1e-3))) }; let two = self.stems.len() > 1;
    let l = vec![self.wood(&k, (22, 28), (12, 16), (7, 9), (5, 5), (3, 3)), self.wood(&k, (9, 12), (7, 8), (5, 6), (3, 4), (3, 2)), self.wood(&k, (5, 7), (4, 5), (3, 4), (3, 2), (0, 0)), self.wood(&k, (4, 4), (3, 3), (3, if two { 2 } else { 3 }), (0, 0), (0, 0))];
    finish(l, stack(&at, &|y| self.r * (1.0 - self.taper * 0.8 * y / ax[39].y) * 1.12 + 0.03, shape_h, 2))
}
}
fn dead_tree() -> Built { Dead { seed: 307, h: 6.9, r: 0.37, taper: 0.74, hollow: (4.15, 1.45), stems: &[(&[[-0.10, -0.45, 0.0], [0.0, 0.5, 0.02], [0.34, 1.7, 0.20], [0.22, 2.9, 0.02], [0.74, 4.0, -0.22], [0.72, 5.1, 0.08], [1.18, 6.0, 0.12]], 0.37, 0.74)],
    limbs: &[(0, 0.42, 2.55, 2.7, 0.42), (0, 0.50, 0.15, 3.1, 0.28), (0, 0.59, 4.75, 2.4, 0.48), (0, 0.68, 1.45, 2.3, 0.60), (0, 0.77, 3.35, 2.0, 0.72), (0, 0.86, 5.7, 1.7, 0.80), (0, 0.95, 2.2, 1.2, 0.95)] }.build(4.6) }
/// Forked: the thick stem snapped at 4 m, the thin one goes on to 8 m.
fn dead_tree_b() -> Built { Dead { seed: 331, h: 8.0, r: 0.44, taper: 0.46, hollow: (2.2, 0.85), stems: &[(&[[0.06, -0.45, 0.0], [0.0, 0.5, 0.0], [-0.12, 1.5, 0.05], [-0.55, 2.8, 0.12], [-1.10, 4.2, 0.20]], 0.44, 0.46), (&[[-0.10, 1.65, 0.05], [0.36, 2.7, -0.10], [0.95, 4.1, -0.25], [1.05, 5.8, -0.05], [1.75, 7.6, -0.20]], 0.25, 0.72)],
    limbs: &[(0, 0.62, 3.6, 1.9, 0.12), (0, 0.80, 1.7, 1.1, 0.35), (1, 0.42, 0.25, 1.9, 0.45), (1, 0.60, 2.9, 1.5, 0.70), (1, 0.76, 5.1, 1.4, 0.75), (1, 0.90, 1.1, 1.0, 0.90)] }.build(3.8) }

pub fn entries() -> Vec<Entry> { vec![("pine_a", pine_a), ("pine_b", pine_b), ("pine_c", pine_c), ("pine_snow_a", pine_snow_a), ("pine_snow_b", pine_snow_b), ("palm_a", palm_a), ("palm_b", palm_b), ("dead_tree", dead_tree),
    ("pine_young", pine_young), ("pine_old", pine_old), ("pine_c_young", pine_c_young), ("pine_c_old", pine_c_old), ("pine_snow_young", pine_snow_young), ("palm_young", palm_young), ("dead_tree_b", dead_tree_b)] }

#[cfg(test)]
mod t {
    use super::*;
    /// Budgets, switch distances, colliders, openness floor and repeatability of every tree in this file.
    #[test]
    fn conifer_contract() {
        for (n, f) in entries() { let (a, b) = (f(), f()); assert_eq!(a.lods.len(), 4, "{n} lods"); let mut last = (usize::MAX, 0.0);
            for (i, (m, d)) in a.lods.iter().enumerate() { let t = m.idx.len() / 3; assert!(t < last.0 && *d > last.1, "{n} lod {i}: {t} tris, {d} m"); last = (t, *d); assert!(m.idx.iter().all(|k| (*k as usize) < m.verts.len()), "{n} index");
                assert!(m.verts.iter().all(|v| v.p().is_finite() && v.n().is_finite() && v.col[3] >= 115), "{n} lod {i} vertex"); let lo = m.bounds().0.y; assert!(lo <= 0.0 && lo > -4.0, "{n} lod {i} base {lo}");
                assert!(m.idx == b.lods[i].0.idx && m.verts.iter().zip(&b.lods[i].0.verts).all(|(p, q)| p.pos == q.pos && p.col == q.col), "{n} differs between two builds"); }
            assert!(a.lods[0].0.idx.len() / 3 <= 6000 && last.0 <= 120 && last.1 >= 900.0, "{n} budget"); assert!(!a.shapes.is_empty() && a.shapes.iter().all(|s| matches!(s, Shape::Cyl { .. })), "{n} colliders"); }
    }
}
