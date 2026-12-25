//! Long hair that swings, trails in the wind and stays out of head, neck, shoulders and back.
//!
//! The same goes for scarf ends at the back of a head. An outfit's loose hair is bound to one joint, `J::HairA`, so it can only turn as a board. While loading, [`HairRig::new`] makes a second version of the
//! mesh: it finds the single locks, gathers neighbours into a few clumps and hangs every clump on a [`Chain`] of three links. Those links are extra bones
//! behind the skeleton's own. [`Hair`] moves them for one person. Outfits without loose hair have no rig and cost nothing.
//!
//! Whoever's hair flies even at rest stands in a breeze of their own. Flags on their back then flutter as well, each on two bones and in its own time.
use crate::{body, wind::flutter, Capsule, Chain, Motion, Wind};
use glam::{Mat4, Quat, Vec3};
use pal_core::{mesh::{MeshData, SkinAttr}, skeleton::{J, JN}};
use std::{collections::HashMap, sync::Arc};

/// Links per clump. Three bend visibly; more only cost.
pub const LINKS: usize = 3;
/// More clumps fall apart into strings, fewer move like a curtain.
const CLUMPS: usize = 8;
/// Share of `HairA` from which a vertex counts as loose, and from which it follows its link wholly.
const LOOSE: f32 = 0.02;
const FREE: f32 = 0.22;
/// Bodies further than this from the resting hair are not looked at, metres.
const REACH: f32 = 0.26;
/// How far a clothed back reaches behind the spine, metres.
const BACK: f32 = 0.135;

/// Half the thickness of a clump: so far its middle keeps from the body, unless it already lies closer at rest.
const THICK: f32 = 0.022;

/// What is shorter than this is the end of a scarf, metres.
const SCARF: f32 = 0.20;

/// Roots further apart than this do not come out of one cord, metres.
const CORD: f32 = 0.09;

/// Bones per flag on the back.
const FOLDS: usize = 2;
/// How far the end of a flag goes up and down from its place, and out from the back, metres; and the most it turns, radians.
const FLY: f32 = 0.066;
const TURN: f32 = 0.54;
/// How much later than its neighbour a flag feels a gust, seconds: about a third of its beat.
const LATER: f32 = 0.43;
/// Joints that things swinging on the back hang on.
const SWING: [J; 3] = [J::Back1, J::Back2, J::Back3];

/// One clump at rest: the line through its middle, root first.
type Line = [Vec3; LINKS + 1];

/// An outfit whose hair can move, shared by everybody who wears it.
pub struct HairRig {
    /// The outfit's meshes, near to far, with the hair bound to the links. Everything else is as it was.
    pub lods: Vec<MeshData>,
    clumps: Vec<Line>,
    flags: Vec<Flag>,
    /// Share of `HairA` along every link: how the hair hangs when it is not simulated.
    share: Vec<[f32; LINKS]>,
    /// What the hair must stay out of, bind pose.
    bodies: Vec<Capsule>,
}

impl HairRig {
    /// `lods`: the outfit, near to far, skinned to the shared skeleton. None if it has no loose hair.
    pub fn new(lods: &[MeshData]) -> Option<HairRig> {
        let near = lods.first()?;
        let locks = locks(near);
        if locks.is_empty() { return None }
        let clump_of = gather(&locks.iter().map(|l| l.line).collect::<Vec<_>>());
        let count = clump_of.iter().max()? + 1;
        let clumps: Vec<Line> = (0..count).map(|c| middle(locks.iter().zip(&clump_of).filter(|(_, k)| **k == c).map(|(l, _)| l))).collect();

        let mut of_vertex: HashMap<u32, usize> = HashMap::new();
        for (lock, clump) in locks.iter().zip(&clump_of) { for v in &lock.verts { of_vertex.insert(*v, *clump); } }
        let flags = if clumps.iter().any(flies) { flags(near) } else { vec![] };
        let first = count * LINKS;
        let lods = lods.iter().enumerate().map(|(level, mesh)| {
            let mut mesh = mesh.clone();
            hoist(&mut mesh, &flags, first);
            for i in 0..mesh.skin.len().min(mesh.verts.len()) {
                let loose = looseness(&mesh.skin[i]);
                if loose < LOOSE { continue }
                let p = mesh.verts[i].p();
                // far versions are simplified across locks, so there the nearest clump takes the vertex
                let own = of_vertex.get(&(i as u32)).filter(|_| level == 0).copied();
                let clump = own.unwrap_or_else(|| nearest_clump(&clumps, p));
                mesh.skin[i] = bind(clump, along(&clumps[clump], p).0, loose);
            }
            mesh
        }).collect();

        let share = clumps.iter().map(|line| std::array::from_fn(|k| { let f = if k + 1 == LINKS { 0.8 } else { 0.5 }; share_at(near, line[k].lerp(line[k + 1], f)) })).collect();
        let near_hair = |c: &Capsule| clumps.iter().flatten().any(|p| { let ab = c.b - c.a; let t = ((*p - c.a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0); p.distance(c.a + ab * t) - c.ra.max(c.rb) < REACH });
        // hair hanging on the back must not count as back
        let bald = without_hair(near);
        let flying = swinging(&bald, &clumps);
        // the last one has the last word: between a ribbon and an arm, hair gives way to the arm
        let bodies = flying.into_iter().chain(body::fit(&bald, |_| false).into_iter().map(bare_back)).filter(near_hair).map(|c| Capsule { ra: c.ra + THICK, rb: c.rb + THICK, ..c }).collect();
        Some(HairRig { lods, clumps, flags, share, bodies })
    }

    /// Bones an instance of these meshes needs: the skeleton's, then `extra()` of its own.
    pub fn extra(&self) -> usize { self.clumps.len() * LINKS + self.flags.len() * FOLDS }
    pub fn clumps(&self) -> usize { self.clumps.len() }
    /// Root and end of the flags on the back at rest, bind pose.
    pub fn flags(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ { self.flags.iter().map(|f| (f.root, f.end)) }
    /// Clump `c` at rest, root first, bind pose.
    pub fn line(&self, c: usize) -> &[Vec3] { self.clumps.get(c).map_or(&[], |l| l) }
    pub fn bodies(&self) -> &[Capsule] { &self.bodies }
}

/// One person's hair.
pub struct Hair {
    rig: Arc<HairRig>,
    motion: Motion,
    chains: Vec<Chain>,
    /// Were the chains moving in the last frame?
    live: bool,
    posed: Vec<Capsule>,
    bones: Vec<Mat4>,
    prev: Vec<Mat4>,
    fresh: bool,
}

/// Where the person is this frame.
pub struct Wearer<'a> {
    /// The animator's palette: skinning matrices in model space, `JN` of them.
    pub palette: &'a [Mat4],
    pub root: Mat4,
    pub wind: Wind,
    pub time: f32,
    /// 1 = simulated, 0 = the animator's one bend for all hair, which costs nothing; in between a blend, so that nobody sees the change.
    pub detail: f32,
    /// Things worn on the back, posed, in model space.
    pub worn: &'a [Capsule],
}

impl Hair {
    pub fn new(rig: Arc<HairRig>) -> Hair {
        let chains = rig.clumps.iter().enumerate().map(|(i, line)| hang(line, i, open(&rig.clumps)).clear(&rig.bodies)).collect();
        let n = rig.extra();
        Hair { rig, motion: Motion::default(), chains, live: false, posed: vec![], bones: vec![Mat4::IDENTITY; n], prev: vec![Mat4::IDENTITY; n], fresh: true }
    }
    pub fn rig(&self) -> &Arc<HairRig> { &self.rig }
    /// After a spawn or a jump to another place.
    pub fn reset(&mut self) { self.fresh = true; self.live = false }
    /// A frame without an update.
    pub fn freeze(&mut self) { self.prev.copy_from_slice(&self.bones) }
    /// Matrices of this frame and of the last one, to be put behind the skeleton's.
    pub fn bones(&self) -> (&[Mat4], &[Mat4]) { (&self.bones, &self.prev) }
    /// The simulated line of clump `c`, model space.
    pub fn points(&self, c: usize) -> &[Vec3] { self.chains.get(c).map_or(&[], |c| c.points()) }

    /// The same line as it is drawn, as the head sees it (bind pose).
    pub fn drawn(&self, c: usize) -> &[Vec3] { self.chains.get(c).map_or(&[], |c| c.drawn()) }

    pub fn update(&mut self, w: &Wearer, dt: f32) {
        let (Some(head), Some(hung)) = (w.palette.get(J::Head as usize).copied(), w.palette.get(J::HairA as usize).copied()) else { return };
        if !(head.is_finite() && hung.is_finite() && w.root.is_finite()) { return self.freeze() }
        std::mem::swap(&mut self.bones, &mut self.prev);
        let detail = if w.detail.is_finite() { w.detail.clamp(0.0, 1.0) } else { 0.0 };
        if detail > 0.0 {
            if !self.live { self.motion.reset(); self.chains.iter_mut().for_each(Chain::reset) }
            self.motion.update(w.root, &w.wind, w.time, dt);
            self.posed.clear();
            self.posed.extend(self.rig.bodies.iter().map(|c| { let m = w.palette.get(c.joint as usize).copied().unwrap_or(Mat4::IDENTITY); Capsule { a: m.transform_point3(c.a), b: m.transform_point3(c.b), ..*c } }));
            self.posed.extend_from_slice(w.worn);
            for c in &mut self.chains { c.update(&self.motion, w.palette, &self.posed) }
        }
        self.live = detail > 0.0;
        let links = self.rig.clumps.len() * LINKS;
        let (hair, cloth) = self.bones.split_at_mut(links);
        for (i, (flag, bones)) in self.rig.flags.iter().zip(cloth.chunks_exact_mut(FOLDS)).enumerate() {
            let hoist = w.palette.get(flag.joint as usize).copied().unwrap_or(Mat4::IDENTITY);
            let folds = flag.fly(w.time - (i + 1) as f32 * LATER, detail * self.motion.breeze);
            for (bone, fold) in bones.iter_mut().zip(folds) { *bone = hoist * fold }
        }
        for (i, bone) in hair.iter_mut().enumerate() {
            let (c, k) = (i / LINKS, i % LINKS);
            let calm = blend(head, hung, self.rig.share[c][k]);
            *bone = if detail > 0.0 { blend(calm, self.chains[c].links()[k] * head, detail) } else { calm };
        }
        if self.fresh { self.fresh = false; self.freeze() }
    }
}

/// Is the hair worn open? The locks of a tail all start under one cord, open hair starts all round the head.
fn open(clumps: &[Line]) -> bool { clumps.iter().any(|a| clumps.iter().any(|b| a[0].distance(b[0]) > CORD)) }

/// The chain for clump number `i`. No two answer the wind quite alike, so that a tail opens into strands instead of turning as one piece.
fn hang(line: &Line, i: usize, open: bool) -> Chain {
    let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let (joint, points) = (J::Head as u8, line.to_vec());
    if long < SCARF { return Chain::scarf(joint, points) }
    let mut chain = if flies(line) { Chain::flying_hair(joint, points) } else if open { Chain::open_hair(joint, points) } else { Chain::hair(joint, points) };
    chain.air *= 0.80 + 0.45 * (i as f32 * 0.618).fract();
    chain.lag = 0.12 * (i as f32 * 0.618).fract();
    chain
}

/// Does it stream even at rest, as if there were always wind?
fn flies(line: &Line) -> bool { (line[LINKS] - line[0]).normalize_or(Vec3::NEG_Y).y > -0.7 }

/// A flag on the back at rest, bind pose.
struct Flag {
    root: Vec3,
    end: Vec3,
    /// The joint it swings on, and the largest share that joint has in it: the less, the further its bones must turn for the same way.
    joint: u8,
    share: f32,
}

impl Flag {
    /// What its bones do on top of the joint: the outer one turns further and a little later. A flag goes up and down and away from the back, never into it.
    fn fly(&self, time: f32, much: f32) -> [Mat4; FOLDS] {
        let long = self.root.distance(self.end).max(0.05);
        let way = (self.end - self.root) / long;
        let turn = |time: f32, part: f32| {
            let (rise, sway) = flutter(time);
            let most = (FLY / long).min(TURN) * part * much / self.share;
            Quat::from_scaled_axis(way.cross(Vec3::Y) * (rise * most) + way.cross(Vec3::Z) * ((0.5 + 0.5 * sway) * most * 0.6))
        };
        let round = |at: Vec3, q: Quat| Mat4::from_translation(at) * Mat4::from_quat(q) * Mat4::from_translation(-at);
        let inner = round(self.root, turn(time, 0.7));
        [inner, inner * round(self.root.lerp(self.end, 0.5), turn(time - 0.14, 0.9))]
    }
    /// How far along the flag `p` lies, 0 hoist .. 1 end.
    fn along(&self, p: Vec3) -> f32 { let way = self.end - self.root; ((p - self.root).dot(way) / way.length_squared().max(1e-8)).clamp(0.0, 1.0) }
}

/// Share of one joint in a vertex.
fn share_of(s: &SkinAttr, joint: u8) -> f32 { (0..4).filter(|k| s.joints[*k] == joint).map(|k| s.weights[k] as f32 / 255.0).sum() }

/// Pieces of cloth that hang on a swinging joint and stand out sideways from their hoist. Coat tails and straps hang down and are left alone.
fn flags(m: &MeshData) -> Vec<Flag> { cloths(m).into_iter().map(|(flag, _)| flag).collect() }

fn cloths(m: &MeshData) -> Vec<(Flag, Vec<u32>)> {
    let swings = |s: &SkinAttr| SWING.iter().map(|j| share_of(s, *j as u8)).sum::<f32>();
    pieces(m, |s| swings(s) >= LOOSE).into_iter().filter(|v| v.len() >= 24).filter_map(|verts| {
        let total = |j: u8| verts.iter().map(|i| share_of(&m.skin[*i as usize], j)).sum::<f32>();
        let joint = SWING.iter().map(|j| *j as u8).max_by(|a, b| total(*a).total_cmp(&total(*b)))?;
        let of = |i: u32| share_of(&m.skin[i as usize], joint);
        let share = verts.iter().map(|i| of(*i)).fold(0.0, f32::max);
        let at = |i: u32| m.verts[i as usize].p();
        let mean = |v: &[u32]| v.iter().map(|i| at(*i)).sum::<Vec3>() / v.len().max(1) as f32;
        let held: Vec<u32> = verts.iter().copied().filter(|i| of(*i) < share * 0.2).collect();
        if held.is_empty() || share < 0.2 { return None }
        let root = mean(&held);
        let mut far = verts.clone();
        far.sort_by(|a, b| at(*b).distance_squared(root).total_cmp(&at(*a).distance_squared(root)));
        let end = mean(&far[..far.len().div_ceil(12)]);
        let way = end - root;
        (way.length() > 0.08 && way.y.abs() < 0.6 * way.length()).then_some((Flag { root, end, joint, share }, verts))
    }).collect()
}

/// Gives the swinging share of every flag's vertices to the flag's own bones, which begin at `first` behind the skeleton's.
fn hoist(m: &mut MeshData, flags: &[Flag], first: usize) {
    if flags.is_empty() { return }
    for (own, verts) in cloths(m) {
        // the far versions of a mesh have fewer vertices, not other flags
        let off = |f: &Flag| f.root.distance(own.root) + f.end.distance(own.end);
        let Some((i, flag)) = flags.iter().enumerate().min_by(|a, b| off(a.1).total_cmp(&off(b.1))) else { continue };
        if off(flag) > 0.15 { continue }
        for v in verts {
            let outer = pal_core::math::smoothstep(0.35, 0.75, flag.along(m.verts[v as usize].p()));
            let s = &mut m.skin[v as usize];
            let bone = |k: usize| (JN + first + i * FOLDS + k) as u8;
            let Some(slot) = (0..4).find(|k| s.weights[*k] > 0 && s.joints[*k] == flag.joint) else { continue };
            let whole = s.weights[slot];
            let part = (whole as f32 * outer).round() as u8;
            match (0..4).find(|k| s.weights[*k] == 0) {
                Some(free) if part > 0 => { (s.joints[free], s.weights[free]) = (bone(1), part); (s.joints[slot], s.weights[slot]) = (bone(0), whole - part) }
                _ => s.joints[slot] = bone(if outer > 0.5 { 1 } else { 0 }),
            }
        }
    }
}

/// Ribbons and flags that swing on the back, where the hair can reach them: two capsules along them.
fn swinging(m: &MeshData, clumps: &[Line]) -> Vec<Capsule> {
    let loose = |s: &SkinAttr| (0..4).filter(|k| s.joints[*k] == J::Back1 as u8).map(|k| s.weights[k] as u32).sum::<u32>() > 128;
    let near = |p: Vec3| clumps.iter().any(|c| along(c, p).1 < REACH);
    let mut points: Vec<Vec3> = m.verts.iter().zip(&m.skin).filter(|(v, s)| loose(s) && near(v.p())).map(|(v, _)| v.p()).collect();
    if points.len() < 24 { return vec![] }
    let mean = |p: &[Vec3]| p.iter().sum::<Vec3>() / p.len().max(1) as f32;
    let farthest = |from: Vec3| points.iter().copied().max_by(|a, b| a.distance_squared(from).total_cmp(&b.distance_squared(from))).unwrap_or(from);
    let end = farthest(mean(&points));
    let way = (farthest(end) - end).normalize_or(Vec3::X);
    points.sort_by(|a, b| a.dot(way).total_cmp(&b.dot(way)));
    points.chunks(points.len().div_ceil(2)).map(|half| {
        let (a, b) = (mean(&half[..half.len().div_ceil(4)]), mean(&half[half.len() * 3 / 4..]));
        let mut off: Vec<f32> = half.iter().map(|p| { let t = ((*p - a).dot(b - a) / (b - a).length_squared().max(1e-8)).clamp(0.0, 1.0); p.distance(a.lerp(b, t)) }).collect();
        off.sort_by(f32::total_cmp);
        let r = off[off.len() / 2];
        Capsule { joint: J::Back1 as u8, a, b, ra: r, rb: r, gear: false }
    }).collect()
}

/// A trunk capsule without the straps, rods and boxes worn on the back, which the fit takes for a very round back.
fn bare_back(c: Capsule) -> Capsule {
    let over = c.a.z + c.ra - BACK;
    if c.a.y != c.b.y || over <= 0.0 { return c }
    let shift = Vec3::Z * (over * 0.5);
    Capsule { a: c.a - shift, b: c.b - shift, ra: c.ra - over * 0.5, rb: c.rb - over * 0.5, ..c }
}

/// What skinning does with two bones of weight `1 - t` and `t`.
fn blend(a: Mat4, b: Mat4, t: f32) -> Mat4 { a * (1.0 - t) + b * t }

fn looseness(s: &SkinAttr) -> f32 { (0..4).filter(|k| s.joints[*k] == J::HairA as u8).map(|k| s.weights[k] as f32 / 255.0).sum() }

/// The outfit without what hangs from the head.
fn without_hair(m: &MeshData) -> MeshData {
    let keep = |i: usize| m.skin.get(i).is_some_and(|s| looseness(s) < LOOSE);
    let kept: Vec<usize> = (0..m.verts.len()).filter(|i| keep(*i)).collect();
    MeshData { verts: kept.iter().map(|i| m.verts[*i]).collect(), idx: vec![], skin: kept.iter().map(|i| m.skin[*i]).collect() }
}

/// Mean share of `HairA` round a point.
fn share_at(m: &MeshData, p: Vec3) -> f32 {
    let (mut sum, mut total) = (0.0, 1e-6);
    for (v, s) in m.verts.iter().zip(&m.skin) {
        let loose = looseness(s);
        if loose < LOOSE { continue }
        let w = (-v.p().distance_squared(p) / (0.03 * 0.03)).exp();
        sum += loose * w;
        total += w;
    }
    sum / total
}

struct Lock {
    /// Its loose vertices.
    verts: Vec<u32>,
    line: Line,
}

/// The single locks of the finest mesh: pieces of connected triangles that hold loose hair.
fn locks(m: &MeshData) -> Vec<Lock> { pieces(m, |s| looseness(s) >= LOOSE).into_iter().filter(|v| v.len() >= 8).map(|verts| Lock { line: line_through(m, &verts), verts }).collect() }

/// Vertices that `count`, sorted into pieces of connected triangles.
fn pieces(m: &MeshData, count: impl Fn(&SkinAttr) -> bool) -> Vec<Vec<u32>> {
    if m.skin.len() != m.verts.len() { return vec![] }
    let hair: Vec<bool> = m.idx.chunks_exact(3).map(|t| t.iter().any(|i| m.skin.get(*i as usize).is_some_and(&count))).collect();
    // vertices are doubled along seams of the uvs: the same place is the same point
    let mut places: HashMap<[i32; 3], u32> = HashMap::new();
    let mut group: Vec<u32> = (0..m.verts.len() as u32).collect();
    fn top(group: &mut [u32], mut i: u32) -> u32 { while group[i as usize] != i { group[i as usize] = group[group[i as usize] as usize]; i = group[i as usize] } i }
    for (t, hair) in m.idx.chunks_exact(3).zip(&hair) {
        if !hair { continue }
        for i in t {
            let same = *places.entry(m.verts[*i as usize].pos.map(|x| (x * 2e4).round() as i32)).or_insert(*i);
            let (a, b, c) = (top(&mut group, *i), top(&mut group, same), top(&mut group, t[0]));
            let low = a.min(b).min(c);
            for g in [a, b, c] { group[g as usize] = low }
        }
    }
    let mut pieces: HashMap<u32, usize> = HashMap::new();
    let mut verts: Vec<Vec<u32>> = vec![];
    for i in 0..m.verts.len() as u32 {
        if !count(&m.skin[i as usize]) { continue }
        let piece = *pieces.entry(top(&mut group, i)).or_insert_with(|| { verts.push(vec![]); verts.len() - 1 });
        verts[piece].push(i);
    }
    verts
}

/// A line through the middle of a lock. Hair is looser the further it is from the head, so looseness is the way along it.
fn line_through(m: &MeshData, verts: &[u32]) -> Line {
    let mut sorted: Vec<(f32, Vec3)> = verts.iter().map(|i| (looseness(&m.skin[*i as usize]), m.verts[*i as usize].p())).collect();
    let start = sorted.iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(Vec3::ZERO, |v| v.1);
    // where looseness is at its limit, distance goes on counting
    sorted.sort_by(|a, b| (a.0 + a.1.distance(start) * 3.0).total_cmp(&(b.0 + b.1.distance(start) * 3.0)));
    let mean = |from: usize, to: usize| { let part = &sorted[from.min(sorted.len() - 1)..to.clamp(1, sorted.len())]; part.iter().map(|v| v.1).sum::<Vec3>() / part.len().max(1) as f32 };
    let n = sorted.len();
    std::array::from_fn(|k| { let at = k * n / LINKS; mean(at.saturating_sub(n / 10), (at + n / 10).max(at.saturating_sub(n / 10) + 1)) })
}

/// Which clump each lock belongs to: locks that lie side by side move together. Same input, same answer.
fn gather(lines: &[Line]) -> Vec<usize> {
    let apart = |a: &Line, b: &Line| (0..=LINKS).map(|k| a[k].distance_squared(b[k])).sum::<f32>();
    // seeds as far from each other as can be, beginning with the first lock
    let mut seeds = vec![lines[0]];
    while seeds.len() < CLUMPS.min(lines.len()) {
        let far = lines.iter().map(|l| seeds.iter().map(|s| apart(l, s)).fold(f32::MAX, f32::min)).enumerate().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        match far { Some((i, d)) if d > 4e-4 => seeds.push(lines[i]), _ => break }
    }
    let nearest = |seeds: &[Line], l: &Line| (0..seeds.len()).min_by(|a, b| apart(l, &seeds[*a]).total_cmp(&apart(l, &seeds[*b]))).unwrap_or(0);
    for _ in 0..12 {
        let of: Vec<usize> = lines.iter().map(|l| nearest(&seeds, l)).collect();
        for (c, seed) in seeds.iter_mut().enumerate() {
            let own: Vec<&Line> = lines.iter().zip(&of).filter(|(_, k)| **k == c).map(|(l, _)| l).collect();
            if !own.is_empty() { *seed = std::array::from_fn(|k| own.iter().map(|l| l[k]).sum::<Vec3>() / own.len() as f32) }
        }
    }
    let of: Vec<usize> = lines.iter().map(|l| nearest(&seeds, l)).collect();
    // numbers without gaps
    let mut used: Vec<usize> = of.clone();
    used.sort_unstable();
    used.dedup();
    of.iter().map(|c| used.binary_search(c).unwrap_or(0)).collect()
}

/// The middle line of a clump; big locks count for more.
fn middle<'a>(locks: impl Iterator<Item = &'a Lock>) -> Line {
    let (mut sum, mut total) = ([Vec3::ZERO; LINKS + 1], 0.0);
    for l in locks { let w = l.verts.len() as f32; for k in 0..=LINKS { sum[k] += l.line[k] * w } total += w }
    sum.map(|p| p / f32::max(total, 1.0))
}

/// How far along a line (0 root .. `LINKS` tip) the point nearest to `p` lies, and its distance from `p`.
fn along(line: &Line, p: Vec3) -> (f32, f32) {
    (0..LINKS).map(|k| { let ab = line[k + 1] - line[k]; let t = ((p - line[k]).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0); (k as f32 + t, p.distance(line[k] + ab * t)) })
        .min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0.0, 0.0))
}
fn nearest_clump(clumps: &[Line], p: Vec3) -> usize { (0..clumps.len()).min_by(|a, b| along(&clumps[*a], p).1.total_cmp(&along(&clumps[*b], p).1)).unwrap_or(0) }

/// Head at the root, then from link to link without a kink.
fn bind(clump: usize, at: f32, loose: f32) -> SkinAttr {
    let free = pal_core::math::smoothstep(LOOSE, FREE, loose);
    let mid = (at - 0.5).clamp(0.0, (LINKS - 1) as f32);
    let k = (mid as usize).min(LINKS - 2);
    let f = pal_core::math::smoothstep(0.0, 1.0, mid - k as f32);
    let bone = |k: usize| (JN + clump * LINKS + k) as u8;
    let (a, b) = ((free * (1.0 - f) * 255.0).round() as u8, (free * f * 255.0).round() as u8);
    SkinAttr { joints: [J::Head as u8, bone(k), bone(k + 1), 0], weights: [255 - a.saturating_add(b), a, b.min(255 - a), 0] }
}
