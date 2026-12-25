//! High Summer: the shared woman's body and the two heads of Dulse (34) and Leadline (27).
//!
//! The body is one closed field in metres, bind pose, negative inside: torso, neck, arms, legs and feet run into each other without seams.
//! It is cut into three meshes (body, head, hands) at places where the skin weights of both sides agree, so the cuts never open.
//! Swimwear is the same field, lifted by its thickness and cut out by a zone, so it always lies on the skin.
use super::{face::*, form::hand, hem::OVER, rig::*, sculpt::*, swim_face::*, swim_gear::*, swim_hair::*};
use pal_core::math::sdf::{cone, ellipsoid, si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::J;
use pal_core::*;

/// Cut between head and body: up here only the neck is left of either field.
const NECK_CUT: f32 = 1.524;
/// Cut between arm and hand, measured along the arm; both skin masks weigh the same above it.
const HAND_CUT: f32 = WRIST - 0.105;
/// Hand size, 1 = life size; the grips of the guns expect hands near 1.2.
const HAND: f32 = 1.20;
const SUIT_THICK: f32 = 0.0035;

/// Measured outline of an athletic adult woman: narrow waist, full hips and thighs, soft shoulders.
pub struct Woman {
    /// Skull only: the base every lock of hair is placed on.
    pub head: Head,
    pub face: SoftHead,
    torso: Prof<4>,
    arm: Prof<2>,
    leg: Prof<4>,
}

impl Woman {
    pub fn new(face: Soft) -> Self {
        let skull = Face { width: 0.98 * face.wide, jaw: 0.80, chin: 0.76, ..Default::default() };
        // height: half width, front depth, back depth, exponent (2 = ellipse)
        let torso = Prof::new(&[
            (0.80, [0.118, 0.074, 0.090, 2.0]),
            (0.86, [0.158, 0.088, 0.110, 2.1]),
            (0.92, [0.177, 0.097, 0.125, 2.1]),
            (0.98, [0.158, 0.096, 0.110, 2.1]),
            (1.04, [0.139, 0.092, 0.089, 2.05]),
            (1.10, [0.123, 0.084, 0.074, 2.05]),
            (1.15, [0.117, 0.082, 0.071, 2.05]),
            (1.20, [0.121, 0.085, 0.077, 2.05]),
            (1.26, [0.133, 0.090, 0.088, 2.1]),
            (1.32, [0.143, 0.091, 0.096, 2.15]),
            (1.38, [0.142, 0.082, 0.096, 2.15]),
            (1.43, [0.120, 0.062, 0.084, 2.1]),
            (1.47, [0.092, 0.046, 0.066, 2.0]),
            (1.51, [0.048, 0.034, 0.048, 2.0]),
            (1.56, [0.030, 0.028, 0.040, 2.0]),
        ]);
        // distance from the shoulder joint: half height, half depth
        let arm = Prof::new(&[
            (-0.05, [0.036, 0.040]),
            (0.00, [0.045, 0.050]),
            (0.05, [0.0485, 0.054]),
            (0.12, [0.0420, 0.0475]),
            (0.19, [0.0360, 0.0400]),
            (0.265, [0.0315, 0.0345]),
            (0.32, [0.0365, 0.0410]),
            (0.38, [0.0335, 0.0375]),
            (0.46, [0.0262, 0.0305]),
            (0.536, [0.0215, 0.0275]),
            (0.60, [0.0215, 0.0275]),
        ]);
        // height: half width, front, back, shift to the outside
        let leg = Prof::new(&[
            (0.04, [0.030, 0.032, 0.034, 0.0]),
            (0.10, [0.0305, 0.032, 0.036, 0.0]),
            (0.18, [0.0345, 0.034, 0.044, 0.0]),
            (0.28, [0.0440, 0.039, 0.062, 0.002]),
            (0.36, [0.0500, 0.042, 0.071, 0.003]),
            (0.44, [0.0465, 0.046, 0.060, 0.001]),
            (0.51, [0.0470, 0.053, 0.048, 0.0]),
            (0.58, [0.0555, 0.064, 0.055, -0.002]),
            (0.68, [0.0700, 0.080, 0.072, -0.004]),
            (0.78, [0.0855, 0.090, 0.087, -0.0065]),
            (0.88, [0.0860, 0.090, 0.098, -0.010]),
            (0.93, [0.0780, 0.082, 0.092, -0.012]),
            (0.98, [0.0560, 0.060, 0.070, -0.022]),
        ]);
        Woman { head: Head::new(skull), face: SoftHead::new(face), torso, arm, leg }
    }

    /// Trunk with bust, seat, shoulder line, collar bones, spine groove and navel.
    fn trunk(&self, p: Vec3) -> f32 {
        let q = vec3(p.x.abs(), p.y, -p.z); // +z = front
        let [half, front, back, n] = self.torso.at(p.y);
        let mut d = super_ell(q.x, q.z, half, front, back, n);
        d = si(d, 0.80 - p.y, 0.02).max(p.y - 1.56);
        if d > if p.y > 1.34 { 0.32 } else { 0.15 } {
            return d;
        }
        // chest: a slope from the collar bone into a round lower half
        let bust = su(ellipsoid(q, vec3(0.067, 1.288, 0.076), vec3(0.062, 0.059, 0.059)), cone(q, vec3(0.088, 1.385, 0.050), vec3(0.069, 1.305, 0.082), 0.022, 0.044), 0.030);
        d = su(d, bust, 0.022);
        // seat and the soft bridge from hip to thigh
        d = su(d, ellipsoid(q, vec3(0.074, 0.900, -0.066), vec3(0.078, 0.080, 0.070)), 0.040);
        d = su(d, ellipsoid(q, vec3(0.096, 0.880, 0.000), vec3(0.080, 0.110, 0.080)), 0.070);
        d = su(d, ellipsoid(q, vec3(0.0, 0.915, -0.058), vec3(0.070, 0.080, 0.066)), 0.030); // flat middle, no deep cleft
        // lower belly, very flat
        d = su(d, ellipsoid(q, vec3(0.0, 1.000, 0.052), vec3(0.082, 0.070, 0.046)), 0.040);
        // back: shoulder blades with a clear lower tip, the muscle over them to the arm, the broad one that closes the armpit behind
        d = su(d, cone(q, vec3(0.074, 1.405, -0.066), vec3(0.086, 1.325, -0.070), 0.030, 0.022), 0.022);
        d = su(d, cone(q, vec3(0.095, 1.425, -0.052), vec3(0.200, 1.428, -0.026), 0.024, 0.026), 0.034);
        d = su(d, cone(q, vec3(0.100, 1.285, -0.050), vec3(0.186, 1.392, -0.020), 0.020, 0.018), 0.036);
        // sloping shoulder line, collar bones
        d = su(d, cone(q, vec3(0.030, 1.500, -0.018), vec3(0.168, 1.458, -0.008), 0.020, 0.034), 0.040);
        d = su(d, cone(q, vec3(0.018, 1.438, 0.044), vec3(0.135, 1.462, 0.018), 0.0065, 0.0070), 0.020);
        // spine groove, middle line of the belly, navel
        let behind = smoothstep(0.0, -0.04, q.z);
        let before = smoothstep(0.03, 0.07, q.z);
        d += 0.0065 * bump(q.x, 0.016) * bump(p.y - 1.18, 0.15) * behind;
        d += 0.0075 * bump(q.x, 0.022) * bump(p.y - 1.37, 0.09) * behind; // between the blades
        d += 0.0022 * bump(q.x, 0.012) * bump(p.y - 1.15, 0.07) * before;
        d + 0.0060 * bump(q.x, 0.0050) * bump(p.y - 1.078, 0.0075) * before
    }

    fn arm(&self, p: Vec3) -> f32 {
        let c = arm_co(ax(p));
        let [up, deep] = self.arm.at(c.x);
        let side = super_ell(c.z, c.y, deep, up, up, 2.05);
        let cap = -0.045 - c.x;
        let d = if cap > -0.03 { si(side, cap, 0.05) } else { side };
        d.max(c.x - 0.62)
    }

    fn leg(&self, p: Vec3) -> f32 {
        let q = ax(p);
        let [half, front, back, shift] = self.leg.at(p.y);
        let mut d = super_ell(q.x - leg_x(p.y) - shift, -q.z, half, front, back, 2.05).max(p.y - 0.985).max(0.06 - p.y);
        if (0.40..0.64).contains(&p.y) {
            d = su(d, ellipsoid(q, vec3(leg_x(0.525), 0.525, -0.040), vec3(0.024, 0.032, 0.018)), 0.030); // kneecap
        }
        d
    }

    /// Bare right foot with five toes (evaluated on |x|), sole at 14 mm: room for a sandal below it.
    fn foot(&self, p: Vec3) -> f32 {
        if p.y > 0.20 {
            return p.y - 0.12;
        }
        let q = Self::to_foot(p);
        let mut d = cone(q, vec3(0.0, 0.118, 0.004), vec3(0.0, 0.052, 0.006), 0.031, 0.029);
        d = su(d, ellipsoid(q, vec3(0.0, 0.038, 0.034), vec3(0.029, 0.029, 0.036)), 0.020); // heel
        d = su(d, cone(q, vec3(-0.004, 0.080, -0.022), vec3(-0.009, 0.040, -0.112), 0.029, 0.020), 0.028); // instep
        d = su(d, cone(q, vec3(0.012, 0.040, -0.010), vec3(0.020, 0.029, -0.098), 0.021, 0.016), 0.026); // outer edge
        for s in [-1.0f32, 1.0] {
            d = su(d, sphere_at(q, vec3(0.031 * s, 0.076, 0.004), 0.0085), 0.014); // ankle bones
        }
        // big toe inside, then four that get shorter
        for (x, z, r) in [(-0.0265f32, -0.170f32, 0.0118f32), (-0.0070, -0.170, 0.0090), (0.0075, -0.163, 0.0084), (0.0205, -0.153, 0.0080), (0.0320, -0.140, 0.0076)] {
            let toe = cone(q, vec3(x * 0.90, 0.030, z + 0.050), vec3(x, 0.0265, z), r * 1.15, r);
            d = su(d, toe, 0.0045);
        }
        d = ss(d, ellipsoid(q, vec3(-0.036, 0.010, -0.055), vec3(0.020, 0.018, 0.040)), 0.014); // arch
        si(d, 0.014 - q.y, 0.004)
    }

    /// World to the frame of the right foot, turned out by 0.10 rad.
    pub fn to_foot(p: Vec3) -> Vec3 {
        let q = ax(p);
        let (x, z) = (q.x - super::form::FX, q.z - 0.02);
        let (s, c) = 0.10f32.sin_cos();
        vec3(x * c + z * s, q.y, -x * s + z * c + 0.02)
    }

    /// Inverse of `to_foot`.
    pub fn from_foot(q: Vec3) -> Vec3 {
        super::form::foot_pt(q.x, q.y, q.z)
    }

    /// The whole skin except the hands and the face.
    pub fn body(&self, p: Vec3) -> f32 {
        let mut d = self.trunk(p);
        if p.y < 1.02 {
            d = su(d, self.leg(p), 0.030);
        }
        if p.y < 0.24 {
            d = su(d, self.foot(p), 0.018);
        }
        if p.y > 0.95 {
            d = su(d, self.arm(p), 0.040);
        }
        if p.y > 1.38 {
            // the trunk fades out below the cut, so that only the neck is left where the head takes over
            d = su(d + 0.08 * smoothstep(1.468, NECK_CUT - 0.002, p.y), self.face.neck(p), 0.030);
        }
        d
    }

    /// How far the skin dives under the swimwear: nothing 3 mm beside the hem, 5 mm just inside it, 15 mm where nobody can look. Keeps skin
    /// from showing through in a long stride.
    fn pressed(&self, p: Vec3) -> f32 {
        let zone = under_suit(p);
        0.0050 * smoothstep(0.003, -0.006, zone) + 0.0100 * smoothstep(-0.004, -0.020, zone)
    }

    /// Paint of the bare skin. Under the swimwear it takes the colour of the suit, so that nothing else can ever show there.
    fn skin(&self, m: MeshData, suit: Rgb) -> MeshData {
        let f = &self.face.s;
        let (skin, blush) = (f.skin, f.blush);
        set_paint(m, Mat::Skin, skin).map(|v| {
            let p = v.p();
            let q = ax(p);
            let along = arm_co(q).x;
            let knee = 0.34 * bump(p.y - 0.522, 0.034) * (p.z < 0.0) as i32 as f32;
            let elbow = if q.x > 0.24 { 0.30 * bump(along - ELBOW, 0.030) } else { 0.0 };
            let shoulder = 0.20 * bump((q - vec3(0.205, 1.468, 0.0)).length(), 0.055);
            let toes = 0.42 * smoothstep(-0.105, -0.165, p.z) * (p.y < 0.08) as i32 as f32;
            let c = mix_rgb([v.col[0], v.col[1], v.col[2]], blush, (knee + elbow + shoulder + toes).min(0.6));
            let c = mix_rgb(c, WET_SAND, 0.78 * sand(p));
            let c = mix_rgb(c, suit, smoothstep(-0.002, -0.005, under_suit(p)));
            v.col[..3].copy_from_slice(&c);
        })
    }

    /// Puts body, head, eyes and hands into the kit; feet only if they can be seen.
    pub fn skin_parts(&self, kit: &mut Kit, barefoot: bool, suit: Rgb) {
        // trunk, arms and legs
        let ends = |p: Vec3| {
            let q = ax(p);
            let wrist = if q.x > 0.30 { arm_co(q).x - HAND_CUT - 0.004 } else { -1.0 }; // the arm's axis runs on through the shins
            above_collar(p).max(wrist).max(0.115 - p.y)
        };
        let whole = |p: Vec3| self.body(p) + self.pressed(p);
        let m = nets(vec3(-0.64, 0.10, -0.20), vec3(0.64, 1.60, 0.22), 0.0070, 0.0040, &|p| whole(p).max(ends(p)));
        let m = reduce(&m, 4500, &|p| {
            let chest = bump((ax(p) - vec3(0.067, 1.29, -0.12)).length(), 0.09);
            let back = bump(p.y - 1.37, 0.09) * smoothstep(0.0, 0.05, p.z);
            0.20 + 0.10 * chest + 0.14 * back + 0.10 * bump(p.y - 0.52, 0.06)
        });
        let m = open_ends(m, &ends, &whole);
        let m = cull_inside(m, &under_suit, 0.010);
        kit.cloth(self.skin(m, suit), Mask::Body, 1.1, 3);
        hips_free_of_arms(kit);
        // feet: finer, for the toes
        if barefoot {
            let foot = |p: Vec3| self.body(p).max(p.y - 0.118);
            let m = nets(vec3(0.05, 0.004, -0.20), vec3(0.20, 0.13, 0.10), 0.0034, 0.0018, &foot);
            let m = open_ends(reduce(&m, 640, &|_| 0.30), &|p| p.y - 0.118, &|p| self.body(p));
            kit.cloth(self.skin(m, suit).mirrored_x(), Mask::Boot, 1.0, 3);
        }
        // hands
        let hands = |p: Vec3| {
            let s = arm_co(ax(p)).x;
            let palm = hand(p, HAND, 0.0) + 0.020 * smoothstep(WRIST - 0.040, WRIST - 0.090, s);
            su(self.arm(p).max(s - WRIST - 0.01), palm, 0.014)
        };
        let (a, b) = (arm_pt(HAND_CUT, 0.0, 0.0), arm_pt(WRIST + 0.23, 0.0, 0.0));
        let m = nets(vec3(a.x - 0.05, b.y - 0.05, -0.105), vec3(b.x + 0.05, a.y + 0.06, 0.080), 0.0031, 0.0018, &|p| hands(p).max(HAND_CUT - arm_co(ax(p)).x));
        let m = reduce(&m, 740, &|p| if arm_co(p).x > WRIST + 0.07 { 0.55 } else { 0.14 });
        let m = open_ends(m, &|p| HAND_CUT - arm_co(ax(p)).x, &hands);
        let (skin, blush) = (self.face.s.skin, self.face.s.blush);
        let m = set_paint(m, Mat::Skin, skin).map(|v| {
            let s = arm_co(v.p()).x;
            let warm = 0.28 * bump(s - WRIST - 0.09, 0.014) + 0.24 * smoothstep(WRIST + 0.13, WRIST + 0.17, s);
            let c = mix_rgb(skin, blush, warm);
            v.col[..3].copy_from_slice(&c);
        });
        kit.cloth(m.mirrored_x(), Mask::Hand, 1.0, 3);
        kit.tag("hands");
        // head and eyes
        let head = self.face.mesh(NECK_CUT - 0.030, &|p| -above_collar(p) - 0.020, 2800).map(|v| {
            // near the cut the head takes over place and direction of the body's surface, then it dives below it
            let up = above_collar(v.p());
            // only where both surfaces nearly agree already: the chin hangs over the same place and must keep its form
            let apart = whole(v.p()).abs();
            let join = smoothstep(0.040, 0.012, up) * smoothstep(0.0050, 0.0020, apart);
            if join > 0.0 {
                let n = grad(&whole, v.p(), 0.004).normalize_or(v.n());
                v.pos = (v.p() - n * (whole(v.p()) * join + 0.0022 * smoothstep(0.000, -0.010, up))).into();
                v.set_n(v.n().lerp(n, join).normalize_or(n));
            }
        });
        kit.cloth(head, Mask::Neck, 2.2, 3);
        self.face.features(kit);
    }

    /// A piece of swimwear: the skin lifted by `lift`, cut out where `zone` is negative.
    pub fn suit_piece(&self, zone: &Field, lift: f32, lo: Vec3, hi: Vec3, tris: usize) -> MeshData {
        let cloth = |p: Vec3| si(self.body(p) - lift, zone(p), 0.0025);
        let m = nets(lo, hi, 0.0040, 0.0022, &cloth);
        let m = cull_inside(m, &|p: Vec3| self.body(p), 0.0050); // the rim reaches down to the skin that dives under it
        reduce(&m, tris, &|p| 0.30 + 0.30 * bump(zone(p), 0.005))
    }

    /// Two-piece: triangle cups with halter and rib band; bottom with side bands and full seat.
    /// The contrasting edge is painted by the bake (`suit_edge`), it has no geometry of its own.
    pub fn swimsuit(&self, kit: &mut Kit, col: Rgb) {
        let skin = |p: Vec3| self.body(p);
        let m = self.suit_piece(&top_zone, SUIT_THICK, vec3(-0.18, 1.20, -0.18), vec3(0.18, 1.44, 0.16), 1150);
        kit.cloth(set_paint(m, Mat::Fabric, col), Mask::Body, 1.2, 3);
        hips_free_of_arms(kit);
        kit.tag(OVER);
        let m = self.suit_piece(&brief_zone, SUIT_THICK, vec3(-0.24, 0.71, -0.20), vec3(0.24, 1.02, 0.22), 1420);
        let mut m = set_paint(m,Mat::Fabric,col);
        for v in &mut m.verts {
            let p = v.p();
            let edge = smoothstep(-0.007,-0.002,brief_zone(p));
            let c = mix_rgb(col, [18,36,68], 0.43*edge);
            v.col[..3].copy_from_slice(&c);
        }
        kit.cloth(m, Mask::Body, 1.2, 3);
        hips_free_of_arms(kit);
        kit.tag(OVER);
        hip_ties(&skin,kit,col);
        // halter: starts thin inside the cloth below the tip of each cup and comes out of it, over the collar bone and round the back of the neck
        let half = [vec3(0.070, 1.388, -0.113), vec3(0.070, 1.416, -0.104), vec3(0.067, 1.448, -0.080), vec3(0.062, 1.484, -0.045), vec3(0.062, 1.512, 0.000), vec3(0.056, 1.524, 0.040), vec3(0.034, 1.530, 0.074), vec3(0.0, 1.530, 0.086)];
        let over: Vec<Vec3> = half.iter().copied().chain(half[..7].iter().rev().map(|p| vec3(-p.x, p.y, p.z))).collect();
        let path = taut(&skin, &over, 43, 0.0018, false);
        let end = |i: usize| i.min(path.len() - 1 - i) as f32;
        let radii: Vec<f32> = (0..path.len()).map(|i| if end(i) < 3.0 { lerp(0.0012, 0.0052, end(i) / 3.0) } else { lerp(0.0052, 0.0036, smoothstep(3.0, 7.0, end(i))) }).collect();
        kit.gear(set_paint(tube(&path, &radii, 5), Mat::Fabric, col), Mask::Body, 1.0, 1);
    }
}

/// Height above the cut between body and head. The cut rises away from the neck, so it crosses the slope of the shoulder steeply.
fn above_collar(p: Vec3) -> f32 {
    let out = vec2(p.x, p.z - 0.024).length() - 0.045;
    p.y - NECK_CUT - 1.1 * out.max(0.0)
}

/// Takes the flat lids off the ends of a cut mesh (`ends` is 0 on them, negative inside) and gives the rims the normals of the whole
/// surface, so that two pieces meet without a line. Reduce first: a lid keeps its rim in shape, an open rim frays.
fn open_ends(mut m: MeshData, ends: &Field, whole: &Field) -> MeshData {
    let on_lid: Vec<bool> = m.verts.iter().map(|v| ends(v.p()) > -0.0018).collect();
    m.idx = m.idx.chunks(3).filter(|t| !t.iter().all(|i| on_lid[*i as usize])).flatten().copied().collect();
    m.compact().map(|v| v.set_n(grad(whole, v.p(), 0.004).normalize_or(v.n())))
}

fn sphere_at(p: Vec3, c: Vec3, r: f32) -> f32 {
    p.distance(c) - r
}


/// Skin and cloth share the same hip crease so the hem stays against the body in a stride.
fn hips_free_of_arms(kit: &mut Kit) {
    let Some(part) = kit.parts.last_mut() else { return };
    part.m.skin = part.m.verts.iter().map(|v| swim_weights(v.p())).collect();
}

fn swim_weights(p: Vec3) -> SkinAttr {
    if p.y >= 1.10 || p.x.abs() >= 0.24 {
        return attr(p, Mask::Body);
    }
    let mut w = weigh(p, Mask::Leg);
    let (left, right) = (J::ThighL as usize, J::ThighR as usize);
    let pull = w[left] + w[right];
    if pull == 0.0 {
        return pack(&w);
    }
    // The crease rises toward the outside of each hip. Keep the centre panel
    // with the pelvis instead of twisting it between two opposing thigh rotations.
    let outer = smoothstep(0.0, 0.135, p.x.abs());
    let crease = lerp(0.820, 0.963, outer);
    let flex = pull.min(smoothstep(crease, crease - 0.175, p.y));
    w[J::Hips as usize] += pull - flex;
    // Spread the remaining pull across the inseam, retaining the ordinary
    // single-leg weights below it.
    let wide = smoothstep(0.742, 0.805, p.y);
    w[right] = flex * lerp(w[right] / pull, smoothstep(-0.060, 0.060, p.x), wide);
    w[left] = flex - w[right];
    pack(&w)
}

/// Triangle cups, negative inside.
fn cup_zone(p: Vec3) -> f32 {
    let q = ax(p);
    let down = ((1.402 - q.y) / 0.150).clamp(0.0, 1.0);
    let centre = 0.070 - 0.004 * down;
    let tip = 1.428 - q.y;
    // the uppermost 45 mm run out into the strap in a point
    let half = if tip < 0.045 { lerp(-0.0010, 0.0223, (tip / 0.045).clamp(0.0, 1.0)) } else { 0.010 + 0.058 * down.powf(0.75) };
    // the outer edge is one curve that bends ever further round the side until it lies on the band; `round` = way round the body from the front
    let behind = (p.z + 0.115).max(0.0);
    let round = q.x + 1.4 * behind * behind / (behind + 0.050);
    let outer = half + 0.020 * down * down / (1.06 - down);
    (round - centre - outer).max(centre - q.x - half).max(-tip).max(1.240 - q.y)
}

const WET_SAND: Rgb = [0x94, 0x7A, 0x54];

/// Wet sand that sticks to feet and shins, 0..1: closed at the sole, in patches up to the middle of the shin. The bake asks it for every texel.
pub fn sand(p: Vec3) -> f32 {
    if p.y > 0.42 {
        return 0.0;
    }
    let patches = 0.5 + 0.5 * noise3(p * 32.0, 12) + 0.20 * noise3(p * 95.0, 13);
    smoothstep(0.40, 0.75, patches + 0.45 - p.y * 2.6)
}

/// Negative under the swimwear, 0 at its hem.
pub fn under_suit(p: Vec3) -> f32 {
    top_zone(p).min(brief_zone(p))
}

/// The whole top.
fn top_zone(p: Vec3) -> f32 {
    su(cup_zone(p), band_zone(p), 0.016)
}

/// Negative within 5.5 mm of a hem of the swimsuit.
pub fn suit_edge(p: Vec3) -> f32 {
    let zone = under_suit(p);
    zone.max(-0.0055 - zone)
}

/// Band under the bust, all round.
fn band_zone(p: Vec3) -> f32 {
    ((p.y - 1.240).abs() - 0.0085).max(ax(p).x - 0.17)
}

/// The lining bridges the inseam. The two curved panels taper into a
/// narrow tie above the widest part of the hip, without wrapping either leg.
fn brief_zone(p: Vec3) -> f32 {
    let x = p.x.abs();
    let front = smoothstep(0.013,0.145,x).powf(0.53);
    let back = smoothstep(0.020,0.163,x).powf(0.77);
    let rear = smoothstep(-0.036,0.045,p.z);
    let rise = lerp(front,back,rear);
    let waist = lerp(0.934,0.951,rear) + lerp(0.044,0.027,rear)*smoothstep(0.0,0.151,x);
    let leg = 0.789 + 0.010*smoothstep(0.,0.025,x) + 0.166 * rise;
    ((leg-p.y)*0.72).max(p.y-waist)
}

// ---------------------------------------------------------------- the two people

/// Dulse, 34: round, full face, broad nose, wide mouth, relaxed lids, freckles.
pub fn dulse_face() -> Soft {
    let hair = rgb(0xB39A6B);
    Soft {
        long: 0.930, wide: 1.070, jaw: 0.86, chin: 0.86, cheek: 2.4, bone: 0.4, nose_w: 1.26, nose_len: 0.92, nose_up: 0.0010, bridge: -0.0015,
        lips: 1.18, mouth: 1.14, smile: 0.0042, grin: 0.0, eye: 1.11, lid: 0.68, low: 1.0, tilt: -0.0004, brow: 1.35, arch: 0.0052, brow_lift: [0.0, 0.0],
        freckles: 0.55, skin: rgb(0xC08C66), blush: rgb(0xBC7658), lip_col: rgb(0xBC7A69), iris: rgb(0x4A7D68), brow_col: mul_rgb(hair, 0.62),
        hairline: Some((DULSE_LINE, mul_rgb(hair, 0.72))),
    }
}

/// Leadline, 27: long face, high cheekbones, narrow straight nose, narrower eyes, one brow up, crooked grin.
pub fn leadline_face() -> Soft {
    let hair = rgb(0x6A4A33);
    Soft {
        long: 0.965, wide: 0.975, jaw: 0.72, chin: 0.72, cheek: 1.35, bone: 0.72, nose_w: 0.76, nose_len: 1.10, nose_up: 0.0, bridge: 0.0035,
        lips: 0.92, mouth: 1.06, smile: 0.0030, grin: 0.0030, eye: 1.09, lid: 0.68, low: 0.82, tilt: 0.0022, brow: 1.25, arch: 0.0050, brow_lift: [-0.0010, 0.0065],
        freckles: 0.0, skin: rgb(0xD2A07A), blush: rgb(0xCB8468), lip_col: rgb(0xC98674), iris: rgb(0x5A7A56), brow_col: mul_rgb(hair, 0.80),
        hairline: Some((LEADLINE_LINE, mul_rgb(hair, 0.85))),
    }
}

pub fn dulse_body() -> Kit {
    let w = Woman::new(dulse_face());
    let mut kit = Kit::default();
    let suit = rgb(0x2F8A62);
    w.skin_parts(&mut kit, false, suit);
    w.swimsuit(&mut kit, suit);
    dulse_gear(&w, &mut kit);
    dulse_hair(&w, &mut kit, rgb(0xB39A6B), rgb(0xD8C79E));
    kit
}

pub fn leadline_body() -> Kit {
    let w = Woman::new(leadline_face());
    let mut kit = Kit::default();
    let suit = rgb(0x3E7DBE);
    w.skin_parts(&mut kit, true, suit);
    w.swimsuit(&mut kit, suit);
    leadline_gear(&w, &mut kit, suit);
    leadline_hair(&w, &mut kit, rgb(0x6A4A33), rgb(0xD9BE86), rgb(0xF2EEE4));
    kit
}

/// A bald head in a given skin, to judge the form alone: two faces must stay two people without hair and colour.
pub fn bald(mut face: Soft, skin: Rgb) -> Kit {
    face.hairline = None;
    face.skin = skin;
    let head = SoftHead::new(face);
    let mut kit = Kit::default();
    kit.cloth(head.mesh(1.46, &|p| 1.47 - p.y, 5000), Mask::Neck, 1.0, 3);
    head.features(&mut kit);
    kit
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::skeleton::J;

    #[test]
    fn pelvis_holds_the_panels_while_the_thighs_flex() {
        let hip = |p| {
            let s = swim_weights(p);
            s.joints.iter().zip(s.weights).find(|(j, _)| **j == J::Hips as u8).map_or(0, |(_, w)| w)
        };
        for side in [-1.0, 1.0] {
            for z in [-0.080, 0.105] {
                for (x, y) in [(0.012, 0.810), (0.040, 0.852), (0.075, 0.910)] {
                    let p = vec3(side * x, y, z);
                    assert!(brief_zone(p) <= 0.0);
                    assert!(hip(p) >= 245);
                }
            }
            assert_eq!(hip(vec3(side * 0.165, 0.971, -0.025)), 255);
            let leg = swim_weights(vec3(side * 0.105, 0.740, 0.0));
            assert_eq!(leg.joints[0], if side < 0.0 { J::ThighL } else { J::ThighR } as u8);
            assert_eq!(leg.weights[0], 255);
        }
    }

    /// Budget of an outfit and the room it may take (docs/WARDROBE.md): near mesh under 25k triangles; away from
    /// the arms 0.42 m to each side (hair 0.50), 0.32 m to the back; nothing more than 4 cm above the bare skull.
    #[test]
    fn swimmers_keep_their_limits() {
        let skull = Head::world(vec3(0.0, 0.126, 0.0)).y;
        for (name, kit) in [("dulse", dulse_body()), ("leadline", leadline_body())] {
            let m = kit.merged();
            let on_arm = |s: &SkinAttr| (J::ClavL as u8..=J::ThumbR as u8).contains(&s.joints[0]) || [J::IndexR as u8, J::Index2R as u8].contains(&s.joints[0]);
            let (mut side, mut hair_side, mut back, mut top) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for (v, _) in m.verts.iter().zip(&m.skin).filter(|(_, s)| !on_arm(s)) {
                let hair = v.mat == Mat::Hair as u8;
                *(if hair { &mut hair_side } else { &mut side }) = (if hair { hair_side } else { side }).max(v.pos[0].abs());
                back = back.max(v.pos[2]);
                top = top.max(v.pos[1]);
            }
            println!("{name}: {} triangles, side {side:.3}, hair {hair_side:.3}, back {back:.3}, {:.3} above the skull", m.tris(), top - skull);
            assert!(m.tris() < 25_000, "{name}: {} triangles", m.tris());
            assert!(side <= 0.42 && hair_side <= 0.50 && back <= 0.32, "{name}: side {side}, hair {hair_side}, back {back}");
            assert!(top - skull <= 0.040, "{name}: {} above the skull", top - skull);
        }
    }
}
