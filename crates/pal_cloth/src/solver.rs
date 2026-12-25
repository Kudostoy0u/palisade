//! Extended position-based dynamics with small substeps on grids. One iteration per substep, stretch gets a second pass, and every node is also
//! tethered to the pin above it, so a hanging cloth cannot lengthen however few iterations it gets.
use crate::{fabric::Fabric, pattern::*};
use glam::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Link { a: u16, b: u16, len: f32 }
/// Immutable topology at one resolution.
#[derive(Clone, Debug, Default)]
pub(crate) struct Net {
    pub w: Vec<f32>, pub inv_mass: Vec<f32>, pub area: Vec<f32>, warp: Vec<Link>, weft: Vec<Link>, shear: Vec<Link>, bend: Vec<Link>, pleat: Vec<Link>, tether: Vec<Link>,
    /// left, right, up, down (itself at an edge)
    pub nb: Vec<[u16; 4]>, /// weft neighbours and the least distance they keep sideways, so a cloth never folds over itself
    order: Vec<Link>, pub sign: Vec<f32>, pub flip: Vec<f32>, pub node: Vec<Node>, /// longest way from a pin
    pub arc: Vec<f32>, /// node of the full grid
    pub fine: Vec<u16>,
}
/// Tapered capsule in simulation space at the start and end of the frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Cap { pub a0: Vec3A, pub b0: Vec3A, pub a: Vec3A, pub b: Vec3A, pub ra: f32, pub rb: f32, /// nodes closer than this to their pin ignore it: a swinging arm may not tear cloth off its seam
    pub from: f32, /// a leg: raised through the cloth it lifts it, because hung cloth lies on top
    pub leg: bool, /// an arm: spread through the cloth it stays in front of it
    pub arm: bool, /// where cloth caught by this arm goes, and how firmly: 1 = all the way in one step
    pub way: Vec3A, pub push: f32 }
#[derive(Clone, Debug, Default)]
pub(crate) struct State { pub x: Vec<Vec3A>, pub v: Vec<Vec3A>, pub n: Vec<Vec3A>, p: Vec<Vec3A>, tmp: Vec<Vec3A>, /// position and outward normal of each node's place on the body, start and end of frame
    pub ref0: Vec<(Vec3A, Vec3A)>, pub ref1: Vec<(Vec3A, Vec3A)>, pub air: Vec<Vec3A>, /// nearest node of the layer below
    pub near: Vec<u16>, /// sideways on the body at the end of the frame
    pub side: Vec<Vec3A>, /// toward the pins
    pub up: Vec<Vec3A>, /// where the motion really is while `x` holds the tidied, drawn shape
    raw: Vec<Vec3A>, held: bool, /// how far the garment below holds each node off its place this frame, metres
    room: Vec<f32>, /// per collider the nodes that could meet it this frame: `near_of[c]..near_of[c + 1]` in `hits`
    hits: Vec<u16>, near_of: Vec<u32>, /// the same for the ones that touched or nearly did in the last full look
    close: Vec<u16>, close_of: Vec<u32> }
/// The garment underneath, already moved this frame.
pub(crate) struct Under<'a> { pub net: &'a Net, pub x0: &'a [Vec3A], pub x: &'a [Vec3A], pub n: &'a [Vec3A], pub gap: f32 }
pub(crate) struct Env<'a> { pub fabric: &'a Fabric, pub caps: &'a [Cap], pub ground: Option<(Vec3A, Vec3A)>, pub under: Option<Under<'a>>, pub lift: f32, /// 1 = the wearer lies on his back, as in a slide: the cloth stays with him, 0 = it is free
    pub lie: f32, /// height of the water surface and how the water moves past, solver frame
    pub water: Option<(f32, Vec3A)> }

impl Net {
    /// `stride` 1 = full grid, 2 = every second row and column.
    pub fn new(panels: &[Panel], f: &Fabric, stride: usize) -> Net {
        let mut o = Net::default(); let mut fine0 = 0usize;
        for p in panels {
            let (c, r) = ((p.cols - 1) / stride + 1, (p.rows - 1) / stride + 1); let base = o.w.len(); let id = |i: usize, j: usize| (base + j * c + i) as u16;
            let rest: Vec<Vec3> = (0..c * r).map(|k| (p.cut)((k % c) as f32 / (c - 1) as f32, (k / c) as f32 / (r - 1) as f32)).collect(); let q = |i: usize, j: usize| rest[j * c + i];
            let src = |i: usize, j: usize| j * stride * p.cols + i * stride; let pin = |i: usize, j: usize| p.nodes[src(i, j)].pin;
            for j in 0..r { for i in 0..c {
                let n = p.nodes[src(i, j)]; let (l, rr, u, d) = (i.max(1) - 1, (i + 1).min(c - 1), j.max(1) - 1, (j + 1).min(r - 1)); let area = ((q(rr, j) - q(l, j)) * 0.5).cross((q(i, d) - q(i, u)) * 0.5).length().max(1e-5);
                let m = area * f.mass * if j == r - 1 { 1.0 + f.hem / stride as f32 } else { 1.0 }; o.area.push(area); o.inv_mass.push(1.0 / m); o.w.push(if n.pin { 0.0 } else { 1.0 / m }); o.node.push(n); o.fine.push((fine0 + src(i, j)) as u16);
                o.nb.push([id(l, j), id(rr, j), id(i, u), id(i, d)]);
                let (pu, pv) = (p.nodes[src(rr, j)].pose - p.nodes[src(l, j)].pose, p.nodes[src(i, d)].pose - p.nodes[src(i, u)].pose); o.flip.push(if pu.cross(pv).dot(n.out) < 0.0 { -1.0 } else { 1.0 }); o.sign.push(if pv.cross(n.out).dot(pu) < 0.0 { -1.0 } else { 1.0 });
            } }
            let link = |a: (usize, usize), b: (usize, usize)| Link { a: id(a.0, a.1), b: id(b.0, b.1), len: q(a.0, a.1).distance(q(b.0, b.1)).max(p.nodes[src(a.0, a.1)].pose.distance(p.nodes[src(b.0, b.1)].pose)) }; // eased where the body is wider than the pattern
            let free = |a: (usize, usize), b: (usize, usize)| !(pin(a.0, a.1) && pin(b.0, b.1));
            let add = |v: &mut Vec<Link>, a, b| if free(a, b) { v.push(link(a, b)) };
            // down the cloth from the pins, so load travels the whole length in one pass; across it in two colours, so neither side is favoured
            for j in 1..r { for i in 0..c { add(&mut o.warp, (i, j - 1), (i, j)) } }
            for s in 0..2 { for j in 0..r { for i in (s..c - 1).step_by(2) { add(&mut o.weft, (i, j), (i + 1, j)) } } }
            for s in 0..2 { for j in 1..r { for i in (s..c - 1).step_by(2) { if free((i, j), (i + 1, j)) { let (a, b) = (p.nodes[src(i, j)], p.nodes[src(i + 1, j)]); let d = b.pose - a.pose; let up = p.nodes[src(i, j - 1)].pose; let sd = (a.pose - up).cross(a.out).normalize_or(Vec3::X); o.order.push(Link { len: (d.dot(sd).abs() * 0.30).max(0.002), ..link((i, j), (i + 1, j)) }) } } } }
            for s in 0..2 { for j in 1..r { for i in 0..c - 1 { if (i + j) % 2 == s { add(&mut o.shear, (i, j - 1), (i + 1, j)) } else { add(&mut o.shear, (i + 1, j - 1), (i, j)) } } } }
            for j in 2..r { for i in 0..c { add(&mut o.bend, (i, j - 2), (i, j)) } } for s in 0..4 { for j in 0..r { for i in (s..c.max(2) - 2).step_by(4) { add(&mut o.bend, (i, j), (i + 2, j)); if free((i, j), (i + 2, j)) { let (a, b) = (p.nodes[src(i, j)].pose, p.nodes[src(i + 2, j)].pose); let l = link((i, j), (i + 2, j)); o.pleat.push(Link { len: a.distance(b).min(l.len), ..l }) } } } }
            for i in 0..c { let mut last: Option<(u16, f32)> = None; for j in 0..r { if pin(i, j) { last = Some((id(i, j), 0.0)) } else if let Some(l) = &mut last { l.1 += q(i, j).distance(q(i, j - 1)).max(p.nodes[src(i, j)].pose.distance(p.nodes[src(i, j - 1)].pose)); o.tether.push(Link { a: l.0, b: id(i, j), len: l.1 * 1.004 }) } o.arc.push(last.map_or(0.0, |l| l.1)); } }
            // arc was pushed column by column: put it in node order
            let at = o.arc.len() - c * r; let col: Vec<f32> = o.arc[at..].to_vec(); for j in 0..r { for i in 0..c { o.arc[at + j * c + i] = col[i * r + j] } }
            fine0 += p.cols * p.rows;
        }
        o
    }
    pub fn len(&self) -> usize { self.w.len() }
    /// Unit normals from the grid, pointing away from the body.
    pub fn normals(&self, x: &[Vec3A], n: &mut [Vec3A]) { for ((n, nb), f) in n.iter_mut().zip(&self.nb).zip(&self.flip) { let c = (x[nb[1] as usize] - x[nb[0] as usize]).cross(x[nb[3] as usize] - x[nb[2] as usize]); let l = c.length_squared(); *n = if l > 1e-14 { c * (*f / l.sqrt()) } else { *n } } }
    /// The most stretched thread: its two nodes and its stretch.
    pub fn worst(&self, x: &[Vec3A]) -> (u16, u16, f32) { self.warp.iter().chain(&self.weft).map(|l| (l.a, l.b, x[l.a as usize].distance(x[l.b as usize]) / l.len - 1.0)).fold((0, 0, 0.0), |a, b| if b.2 > a.2 { b } else { a }) }
    /// (largest, 99th percentile) stretch of the threads, 0.03 = 3 %.
    pub fn strain(&self, x: &[Vec3A]) -> (f32, f32) { let mut s: Vec<f32> = self.warp.iter().chain(&self.weft).map(|l| x[l.a as usize].distance(x[l.b as usize]) / l.len - 1.0).collect(); s.sort_by(f32::total_cmp); if s.is_empty() { return (0.0, 0.0) } (s[s.len() - 1], s[(s.len() - 1) * 99 / 100]) }
}
/// `pace`: length of the step, 1 = 1/180 s; what is done bit by bit then comes out alike at any frame rate.
/// Threads: exact against stretching, half-hearted against closing up, so slack turns into folds without fighting the colliders.
fn hard(l: &[Link], w: &[f32], x: &mut [Vec3A], pace: f32) { for l in l { let (a, b) = (l.a as usize, l.b as usize); let d = x[b] - x[a]; let len = d.length().max(1e-6); let c = len - l.len; let k = if c > 0.0 { 1.0 } else { 0.08 * pace }; let s = d * (k * c / (len * (w[a] + w[b]))); x[a] += s * w[a]; x[b] -= s * w[b]; } }
/// Springs of stiffness `k` N/m as compliant constraints. `push`: only when closer than the rest length.
fn soft(l: &[Link], w: &[f32], x: &mut [Vec3A], k: f32, h: f32, push: bool) { let al = 1.0 / (k.max(1e-4) * h * h); for l in l { let (a, b) = (l.a as usize, l.b as usize); let d = x[b] - x[a]; let len = d.length().max(1e-6); let c = len - l.len; if push && c > 0.0 { continue } let s = d * (c / (len * (w[a] + w[b] + al))); x[a] += s * w[a]; x[b] -= s * w[b]; } }
fn tether(l: &[Link], x: &mut [Vec3A]) { for l in l { let (a, b) = (l.a as usize, l.b as usize); let d = x[b] - x[a]; let q = d.length_squared(); if q > l.len * l.len { x[b] = x[a] + d * (l.len / q.sqrt()) } } }

/// Most speed one substep's corrections may hand a node, m/s: a body part moving through cloth moves it, but does not fire it off.
const KICK: f32 = 1.6;
/// How fast cloth comes to rest under somebody who lies down on it, 1/s.
const LAID: f32 = 30.0;
impl State {
    pub fn new(n: &Net) -> State { let z = vec![Vec3A::ZERO; n.len()]; let r = vec![(Vec3A::ZERO, Vec3A::Z); n.len()]; State { x: z.clone(), v: z.clone(), n: vec![Vec3A::Z; n.len()], p: z.clone(), tmp: z.clone(), ref0: r.clone(), ref1: r, air: z, near: vec![0; n.len()], side: vec![Vec3A::X; n.len()], up: vec![Vec3A::Y; n.len()], raw: vec![Vec3A::ZERO; n.len()], held: false, room: vec![0.0; n.len()], hits: Vec::new(), near_of: Vec::new(), close: Vec::new(), close_of: Vec::new() } }
    /// Back from the drawn shape to the moving one; `drop`: keep what is in `x` instead.
    pub fn resume(&mut self, drop: bool) { if self.held && !drop { std::mem::swap(&mut self.x, &mut self.raw) } self.held = false }
    /// One substep of `h` seconds; `t0..t` is its place in the frame, 0..1.
    pub fn step(&mut self, net: &Net, e: &Env, h: f32, t0: f32, t: f32) {
        let f = e.fabric; let n = net.len(); let pace = (h * 180.0).min(1.5); // limits per step are meant for 180 steps a second; the coat makes 120
        let inv = 1.0 / h; let keep = (-f.damp * h).exp(); let g = vec3a(0.0, -9.81 * h, 0.0); net.normals(&self.x, &mut self.n);
        // --- forces and prediction
        let k_air = 0.72 * f.air; // half of air density times a flat plate's drag coefficient
        for i in 0..n {
            self.p[i] = self.x[i]; if net.w[i] == 0.0 { self.x[i] = self.ref0[i].0.lerp(self.ref1[i].0, t); continue }
            let nn = self.n[i]; let a = self.air[i] - self.v[i]; let s = a.length(); let k = k_air * net.area[i] * net.inv_mass[i] * s * h; let k = k / (1.0 + k);
            let mut v = self.v[i] + nn * (a.dot(nn) * k) + a * (k * 0.05) + g; if e.lift > 0.0 { v += nn * (e.lift * s * s * net.area[i] * net.inv_mass[i] * h).min(40.0 * h) } v *= keep;
            // soaked cloth is a little lighter than water: it rises slowly to the surface and trails
            if let Some((top, drift)) = e.water { let under = ((top - self.x[i].y) * 12.0).clamp(0.0, 1.0); if under > 0.0 { v.y += 10.6 * h * under; v += (drift - v) * ((5.0 * h * under).min(1.0)) } }
            self.v[i] = v; self.x[i] += v * h;
        }
        // --- cloth
        let (w, x) = (&net.w[..], &mut self.x[..]); tether(&net.tether, x); hard(&net.warp, w, x, pace); hard(&net.weft, w, x, pace); soft(&net.shear, w, x, f.shear, h, false); soft(&net.bend, w, x, f.bend, h, true); if f.pleat > 0.0 { soft(&net.pleat, w, x, f.pleat, h, false) } hard(&net.weft, w, x, pace); hard(&net.warp, w, x, pace);
        let draw = 1.0 - (-25.0 * h).exp();
        // --- a sheet stays a sheet: columns keep their order, and nothing crawls back up toward its pin
        { let (w, x) = (&net.w[..], &mut self.x[..]); for l in &net.order { let (a, b) = (l.a as usize, l.b as usize); let s = self.side[a]; let g = (x[b] - x[a]).dot(s) - l.len; if g < 0.0 { let k = s * (g * 0.5 * pace / (w[a] + w[b])); x[a] += k * w[a]; x[b] -= k * w[b] } }
          for l in &net.tether { let (a, b) = (l.a as usize, l.b as usize); let d = x[b] - x[a]; let m = l.len * (0.5 + 0.3 * ((l.len - 0.15) * 4.0).clamp(0.0, 1.0)); let q = d.length_squared(); if q < m * m && q > 1e-8 { x[b] += d * ((m / q.sqrt() - 1.0) * 0.2 * pace) } } }
        for i in 0..n { if net.w[i] > 0.0 { let q = self.x[i] - self.ref0[i].0.lerp(self.ref1[i].0, t); let s = q.dot(self.side[i]); let o = s.abs() - net.node[i].side; if o > 0.0 { self.x[i] -= self.side[i] * (o * s.signum() * draw) } } }
        self.bounds(net, t);
        if e.lie > 0.0 { self.lay(net, t, e.lie, h) }
        // --- the layer below
        if let Some(u) = &e.under { self.layer(net, u, t, pace) }
        // --- body
        self.collide(net, e, t0, t, f.friction, true); { let (w, x) = (&net.w[..], &mut self.x[..]); hard(&net.weft, w, x, pace); hard(&net.warp, w, x, pace) } self.collide(net, e, t0, t, 0.0, false);
        // --- limits that hold whatever the input was, then velocities
        // under somebody who lies down, what he wears on the inside has to stay above what he wears on the outside
        let floor = if e.under.is_some() { 0.012 - 0.006 * e.lie } else { 0.012 + 0.012 * e.lie };
        for i in 0..n {
            if net.w[i] > 0.0 {
                let r = self.ref0[i].0.lerp(self.ref1[i].0, t); let q = self.x[i] - r;
                let roam = net.arc[i] * 1.9 + 0.05; let l = q.length_squared(); if l > roam * roam { self.x[i] = r + q * (roam / l.sqrt()) }
                if let Some((o, up)) = e.ground { let d = (self.x[i] - o).dot(up) - floor; if d < 0.0 && d > -0.6 { self.x[i] -= up * d; let rel = self.x[i] - self.p[i]; self.x[i] -= (rel - up * rel.dot(up)) * 0.5 } }
            }
            let v = (self.x[i] - self.p[i]) * inv; self.v[i] = if net.w[i] > 0.0 { (self.v[i] + (v - self.v[i]).clamp_length_max(KICK * pace)).clamp_length_max(9.0) } else { v.clamp_length_max(16.0) };
        }
        // --- internal friction
        let c = (1.0 - (-f.calm * h).exp()) * 0.25; for i in 0..n { let b = &net.nb[i]; self.tmp[i] = self.v[i] + (self.v[b[0] as usize] + self.v[b[1] as usize] + self.v[b[2] as usize] + self.v[b[3] as usize] - self.v[i] * 4.0) * c } std::mem::swap(&mut self.v, &mut self.tmp);
    }
    /// Under somebody who lies on it a garment keeps to the shape it was cut in, with a little play that grows toward the hem.
    fn lay(&mut self, net: &Net, t: f32, lie: f32, h: f32) {
        let draw = lie * (1.0 - (-LAID * h).exp());
        for i in 0..net.len() {
            if net.w[i] == 0.0 { continue }
            let q = self.x[i] - self.ref0[i].0.lerp(self.ref1[i].0, t);
            let play = 0.01 + 0.10 * net.arc[i];
            let far = q.length();
            if far > play { self.x[i] -= q * ((1.0 - play / far) * draw) }
        }
    }
    /// How far a node may lift off its place or sink behind it; and what hangs from the body never turns over above its own seam.
    fn bounds(&mut self, net: &Net, t: f32) { for i in 0..net.len() { if net.w[i] == 0.0 { continue } let o = self.ref1[i].1; let q = self.x[i] - self.ref0[i].0.lerp(self.ref1[i].0, t); let rise = q.dot(self.up[i]) - net.arc[i] * 1.0; if rise > 0.0 && net.node[i].side < 10.0 { self.x[i] -= self.up[i] * rise.min(0.03) } let s = q.dot(o); let k = s.max(-net.node[i].back).min(net.node[i].front.max(self.room[i])); if k != s { self.x[i] += o * (k - s).clamp(-0.03, 0.03) } } }
    /// After the last substep: threads back to length, body cleared, speeds left alone. This is what gets drawn.
    pub fn finish(&mut self, net: &Net, e: &Env, passes: usize) { self.raw.copy_from_slice(&self.x); self.held = true; self.iron(net); for (p, x) in self.p.iter_mut().zip(&self.x) { *p = *x } for pass in 0..passes { let (w, x) = (&net.w[..], &mut self.x[..]); hard(&net.warp, w, x, 1.0); hard(&net.weft, w, x, 1.0); hard(&net.warp, w, x, 1.0); self.bounds(net, 1.0); self.collide(net, e, 1.0, 1.0, 0.0, pass == 0) } }
    /// Takes the zigzag from node to node out of the drawn shape, along the weft and growing toward the hem. A fourth difference: a fold five nodes
    /// wide keeps nine tenths of its depth, two nodes wide vanishes.
    fn iron(&mut self, net: &Net) {
        for i in 0..net.len() { let [l, r, ..] = net.nb[i].map(usize::from); let x = self.x[i]; self.tmp[i] = x; if net.w[i] == 0.0 || l == i || r == i { continue }
            let (a, b) = (self.x[l], self.x[r]); let (ll, rr) = (net.nb[l][0] as usize, net.nb[r][1] as usize); let c = if ll == l { a * 2.0 - x } else { self.x[ll] }; let d = if rr == r { b * 2.0 - x } else { self.x[rr] };
            let k = (net.arc[i] * 3.0).min(1.0) / 16.0; self.tmp[i] = x - (c + d - (a + b) * 4.0 + x * 6.0) * k; }
        std::mem::swap(&mut self.x, &mut self.tmp);
    }
    /// Once a frame, before the substeps: which nodes can come near which collider. A node may travel its present speed and 3 m/s more for the frame of `dt` seconds;
    /// the solver's own limit on corrections keeps it inside that.
    pub fn gather(&mut self, net: &Net, e: &Env, dt: f32) {
        // how far the garment below holds the cloth off its place: there the limit of `Node::front` gives way, and only there
        self.room.fill(0.0);
        if let Some(u) = &e.under {
            for i in 0..net.len() {
                let k = (self.near[i] as usize).min(u.x.len() - 1); let (at, out) = self.ref1[i];
                if net.w[i] > 0.0 && u.x[k].distance_squared(self.x[i]) < 0.0225 { self.room[i] = (u.x[k] - at).dot(out) + u.gap + 0.008 }
            }
        }
        // and an arm that hangs or swings in front of the cloth, as long as it moves it
        for c in e.caps.iter().filter(|c| c.arm && c.push > 0.05) {
            let ab = c.b - c.a; let iv = 1.0 / ab.length_squared().max(1e-8);
            for i in 0..net.len() {
                if net.w[i] == 0.0 || net.arc[i] < c.from { continue }
                let (at, out) = self.ref1[i]; let q = self.x[i] - c.a; let s = (q.dot(ab) * iv).clamp(0.0, 1.0); let r = c.ra + (c.rb - c.ra) * s + e.fabric.gap + 0.006;
                let to = c.a + ab * s - at; let across = (self.x[i] - at - to).reject_from_normalized(out).length_squared();
                if across < r * r { self.room[i] = self.room[i].max(to.dot(out) + (r * r - across).sqrt()) }
            }
        }
        // the cloth round it slopes down from there
        for _ in 0..3 { for i in 0..net.len() { let around = net.nb[i].iter().map(|k| self.room[*k as usize]).fold(0.0, f32::max); self.room[i] = self.room[i].max(around * 0.72) } }
        self.hits.clear(); for i in 0..net.len() { self.tmp[i] = Vec3A::splat(0.03 + (self.v[i].length() + 3.0) * dt) } self.near_of.clear(); self.near_of.push(0);
        for c in e.caps { let r = c.ra.max(c.rb) + e.fabric.gap + if c.leg || c.arm { 0.16 } else { 0.0 } + (c.a - c.a0).length().max((c.b - c.b0).length()); let ab = c.b - c.a; let iv = 1.0 / ab.length_squared().max(1e-8); let mid = (c.a + c.b) * 0.5; let half = ab.length() * 0.5;
            for (i, x) in self.x.iter().enumerate() { if net.w[i] == 0.0 || net.arc[i] < c.from { continue } let r = r + self.tmp[i].x; if x.distance_squared(mid) > (r + half) * (r + half) { continue } let q = *x - c.a; let s = (q.dot(ab) * iv).clamp(0.0, 1.0); if (q - ab * s).length_squared() < r * r { self.hits.push(i as u16) } }
            self.near_of.push(self.hits.len() as u32) }
    }
    /// Out of the body. `all`: look at every node in reach and remember those within 25 mm; otherwise only at the remembered ones. A node caught on the inner side of a limb comes out on its own side, a little per step.
    fn collide(&mut self, net: &Net, e: &Env, t0: f32, t: f32, friction: f32, all: bool) {
        if all { self.close.clear(); self.close_of.clear(); self.close_of.push(0) }
        for (k, c) in e.caps.iter().enumerate() {
            let of = if all { &self.near_of } else { &self.close_of }; let (from, to) = (of.get(k).copied().unwrap_or(0) as usize, of.get(k + 1).copied().unwrap_or(0) as usize); if from >= to { if all { self.close_of.push(self.close.len() as u32) } continue }
            let (a, b) = (c.a0.lerp(c.a, t), c.b0.lerp(c.b, t)); let (da, db) = ((c.a - c.a0) * (t - t0), (c.b - c.b0) * (t - t0)); let ab = b - a; let iv = 1.0 / ab.length_squared().max(1e-8); let (ra, dr) = (c.ra + e.fabric.gap, c.rb - c.ra); let deep = (ra + dr.max(0.0) + 0.16).powi(2);
            for h in from..to.min(if all { self.hits.len() } else { self.close.len() }) { let i = if all { self.hits[h] } else { self.close[h] } as usize;
                let q = self.x[i] - a; let s = (q.dot(ab) * iv).clamp(0.0, 1.0); let d = q - ab * s; let l2 = d.length_squared(); if l2 >= deep { continue } let r = ra + dr * s; let o = self.ref1[i].1; if l2 >= r * r && d.dot(o) > 0.0 && (!(c.leg || c.arm) || d.dot(if c.arm { c.way } else { self.up[i] }) > 0.0) { if all && l2 < (r + 0.025) * (r + 0.025) { self.close.push(i as u16) } continue } if all { self.close.push(i as u16) } let al = o.dot(ab); let al = if c.leg || c.arm { al * al * iv } else { 0.0 }; let o = o * (1.0 - al) + (if c.arm { c.way } else { self.up[i] }) * al; let o = o - ab * (o.dot(ab) * iv); let ol = o.length_squared(); let o = o * ol.max(1e-6).sqrt().recip(); let along = d.dot(o);
                if along < 0.0 && ol > 0.2 { let across = l2 - along * along; if across < r * r { let need = (r * r - across).sqrt() - along; self.x[i] += o * need.min(0.02 * if c.arm { c.push } else { 1.0 }) } continue } if l2 >= r * r { continue }
                let l = l2.sqrt().max(1e-5); let mut m = d / l; if l < 0.5 * r { m = (m * (l / (0.5 * r)) + o * (1.0 - l / (0.5 * r))).normalize_or(o) } let pen = (r - l) * if c.arm { ((net.arc[i] - c.from) * 9.0).clamp(0.10, 1.0) * c.push } else { 1.0 }; self.x[i] += m * pen;
                let rel = self.x[i] - self.p[i] - da.lerp(db, s); let tg = rel - m * rel.dot(m); let tl = tg.length(); if tl > 1e-7 { self.x[i] -= tg * (friction * (pen + 0.0006) / tl).min(1.0) }
            }
            if all { self.close_of.push(self.close.len() as u32) }
        }
    }
    /// Stay on the outer side of the garment below, judged at its nearest node. The nearest node is found by walking the grid from last time's answer.
    fn layer(&mut self, net: &Net, u: &Under, t: f32, pace: f32) {
        let at = |k: usize| u.x0[k].lerp(u.x[k], t);
        for i in 0..net.len() { if net.w[i] == 0.0 { continue } let x = self.x[i]; let mut k = (self.near[i] as usize).min(u.x.len() - 1); let mut b = at(k).distance_squared(x);
            for _ in 0..2 { let from = k; for q in u.net.nb[from] { let d = at(q as usize).distance_squared(x); if d < b { b = d; k = q as usize } } if k == from { break } } self.near[i] = k as u16;
            if b < 0.0225 { let nn = u.n[k]; let d = (x - at(k)).dot(nn) - u.gap; if d < 0.0 { let push = nn * (-d).min(0.008 * pace); self.x[i] += push; } } }
    }
    /// Full search, used after a reset.
    pub fn find_near(&mut self, u: &Under) { for (x, k) in self.x.iter().zip(&mut self.near) { *k = (0..u.x.len()).min_by(|a, b| u.x[*a].distance_squared(*x).total_cmp(&u.x[*b].distance_squared(*x))).unwrap_or(0) as u16 } }
    pub fn sound(&self, limit: f32) -> bool { let m = self.x.iter().chain(&self.v).fold(Vec3A::ZERO, |a, x| a + x.abs()); m.is_finite() && self.x.iter().all(|x| x.length_squared() < limit * limit) }
}
