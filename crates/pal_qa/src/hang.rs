//! What holds a thing that does not stand on anything.
//!
//! Every row of `HANGS` names the thing, the places where it is fastened, and what carries it there. The thing passes only if a carrier really is
//! within `reach` of every fastening; with the carrier missing or too far away it counts as floating. There are no plain exceptions.
//!
//! A new region adds its row here (or sends it to QA). `placement` in tests/roam.rs prints how far the furthest fastening is; `reach` is that
//! distance as the design explains it (radius of the axle, thickness of the rope), never the number that happens to make the test green.
use pal_core::*;

/// One kind of hanging thing.
pub struct Hang {
    /// Mesh name; a `*` at the end stands for any ending.
    pub thing: &'static str,
    /// Every one of them must hold. Two ends with two different carriers are two holds.
    pub holds: &'static [Hold],
}

pub struct Hold {
    /// Meshes that may carry it, written like `thing`. `"*"` is any other object or the ground: only for things that stand on what others built.
    pub by: &'static [&'static str],
    pub at: At,
    /// How far a fastening may be from the carrier's surface, in metres.
    pub reach: f32,
}

pub enum At {
    /// Points in the thing's own metres. Each must lie on the thing itself (within `OWN`), so that a row cannot outlive a changed mesh, and needs a carrier.
    Points(&'static [[f32; 3]]),
    /// A mesh made of many loose pieces, such as a string of lanterns: each piece must touch its carrier with one corner at least.
    EveryPiece,
}
use At::*;

/// How far a fastening point may lie from the surface of the thing it belongs to: half the thickness of a post.
const OWN: f32 = 0.15;

/// Metres beyond reach for the control. More than one, because a hub that sits inside its housing comes near the opposite wall when it is pulled a little.
const PULLS: [f32; 3] = [0.3, 0.8, 1.5];

/// Length of a span of wire in its own metres, as in pal_world's place.rs.
const SPAN: f32 = 44.0;

pub const HANGS: &[Hang] = &[
    // four wires between two poles; a pole may stand up to 10 degrees askew to the line, which moves the outer end by 1.104 m x sin 10 = 0.19 m
    Hang { thing: "world/wires", holds: &[Hold { by: &["clutter/power_pole"], reach: 0.25, at: Points(&[
        [-1.104, 0.0, 0.0], [1.104, 0.0, 0.0], [-0.782, -0.9, 0.0], [0.782, -0.9, 0.0],
        [-1.104, 0.0, SPAN], [1.104, 0.0, SPAN], [-0.782, -0.9, SPAN], [0.782, -0.9, SPAN]]) }] },

    // heights: both ropes of a span lie on the sheaves of dock and tower; the points are the middle of a rope 0.085 m thick
    Hang { thing: "high/rope_w", holds: &[
        Hold { by: &["high/cable_dock"], reach: 0.25, at: Points(&[[-4.5, 0.0, 0.0], [4.5, 0.0, 0.0]]) },
        Hold { by: &["high/cable_tower"], reach: 0.25, at: Points(&[[-4.5, 89.1, -129.4], [4.5, 89.1, -129.4]]) }] },
    Hang { thing: "high/rope_e", holds: &[
        Hold { by: &["high/cable_tower"], reach: 0.25, at: Points(&[[-4.5, 0.0, 0.0], [4.5, 0.0, 0.0], [-4.5, -21.8, -45.6], [4.5, -21.8, -45.6]]) }] },
    // a cabin's origin is the middle of the rope under its four wheels
    // the undersides of the outer wheels; the two cabins ride ropes of different slope. The exact names come before any pattern that would match both
    Hang { thing: "high/cable_cabin", holds: &[Hold { by: &["high/rope_w", "high/rope_e"], reach: 0.12, at: Points(&[[0.0, 0.501, 0.979], [0.0, -0.447, -1.005]]) }] },
    Hang { thing: "high/cable_cabin_steep", holds: &[Hold { by: &["high/rope_w", "high/rope_e"], reach: 0.12, at: Points(&[[0.0, 0.649, 0.889], [0.0, -0.599, -0.923]]) }] },

    // the box over the hold hangs in the frame of the crane trolley; the points are its four upper corners
    // a pane is held at both sides by the posts of its bay; reach: the depth of the groove, its edges stand 1 cm from the post
    Hang { thing: "south/glass_pane", holds: &[Hold { by: &["south/glass_bay"], reach: 0.05, at: Points(&[[-1.17, 0.71, 0.0], [1.17, 0.71, 0.0]]) }] },
    // name boards of the bank street stand on irons that end on the brick; these points lie 3 cm before the ends, measured 3 cm from the wall; reach: that plus 2 cm
    Hang { thing: "south/customs_name", holds: &[Hold { by: &["kit/brick/*"], reach: 0.05, at: Points(&[[-2.4, 0.0, 0.22], [2.4, 0.0, 0.22]]) }] },
    Hang { thing: "south/inn_name", holds: &[Hold { by: &["kit/brick/*"], reach: 0.05, at: Points(&[[-2.9, 0.0, 0.22], [2.9, 0.0, 0.22], [4.75, 2.77, 0.22]]) }] },
    Hang { thing: "south/box_hung", holds: &[Hold { by: &["south/crane_trolley"], reach: 0.12, at: Points(&[[-1.12, 2.6, -2.95], [1.12, 2.6, -2.95], [-1.12, 2.6, 2.95], [1.12, 2.6, 2.95]]) }] },

    // the plumb needle over the Squall Table; its origin is its top, the ceiling starts 3 cm above
    Hang { thing: "high/squall_needle", holds: &[Hold { by: &["high/squall_hut"], reach: 0.05, at: Points(&[[0.0, 0.0, 0.0]]) }] },

    // fair wheel: hub on an axle of 0.26 m radius, gondolas on pivot rods of 0.06 m radius
    Hang { thing: "plain/windflower_rotor", holds: &[Hold { by: &["plain/windflower_frame"], reach: 0.30, at: Points(&[[0.0, 0.0, 1.0], [0.0, 0.0, -1.68]]) }] }, // back and front end of the hub
    Hang { thing: "plain/windflower_gondola", holds: &[Hold { by: &["plain/windflower_rotor"], reach: 0.10, at: Points(&[[0.0, 0.0, -1.0], [0.0, 0.0, 1.0]]) }] },

    // Carillon: the span wire over the tram tracks, one end in each pole; the points lie on the pole's axis: its radius there is 0.073 m, half the wire 0.02 m
    Hang { thing: "city/tram_wire", holds: &[
        Hold { by: &["city/tram_pole_n"], reach: 0.10, at: Points(&[[0.0, 6.35, -6.4]]) },
        Hold { by: &["city/tram_pole_s"], reach: 0.10, at: Points(&[[0.0, 6.35, 6.4]]) }] },

    // Lanternmouth: a house lantern hangs by its rod under the beam of the covered walk
    Hang { thing: "lantern/house_lantern", holds: &[Hold { by: &["kit/shophouse/arcade*", "kit/shophouse/skirt_roof*"], reach: 0.05, at: Points(&[[0.0, 1.45, 0.0]]) }] },
    // what hangs on the end walls of the houses (region_lantern_walls.rs): its origin lies on the face of the wall, and the points are its own back
    Hang { thing: "lantern/wall_sign_*", holds: &[Hold { by: &["kit/shophouse/side_*", "kit/shophouse/party_*"], reach: 0.03, at: Points(&[[-1.9, -1.2, 0.0], [1.9, -1.2, 0.0], [-1.9, 1.2, 0.0], [1.9, 1.2, 0.0]]) }] }, // 24 Dec: gable at the west gate, QA yes
    Hang { thing: "lantern/wall_win*", holds: &[Hold { by: &["kit/shophouse/side_*"], reach: 0.03, at: Points(&[[-0.5, 0.04, 0.0], [0.5, 0.04, 0.0], [-0.5, 1.27, 0.0], [0.5, 1.27, 0.0]]) }] },
    Hang { thing: "lantern/wall_wash*", holds: &[Hold { by: &["kit/shophouse/side_*"], reach: 0.03, at: Points(&[[-1.5, 0.0, 0.0], [1.5, 0.0, 0.0], [-1.5, -0.28, 0.0], [1.5, -0.28, 0.0]]) }] },
    // a rain pipe: held by a strap in the wall of each storey, twice, and its stone dish lies on the paving
    Hang { thing: "lantern/wall_pipe", holds: &[
        Hold { by: &["kit/shophouse/side_*"], reach: 0.05, at: Points(&[[0.0, 1.35, 0.0], [0.0, 3.05, 0.0], [0.0, 5.05, 0.0], [0.0, 6.75, 0.0]]) },
        Hold { by: &["*"], reach: 0.05, at: Points(&[[0.3, 0.0, -0.395], [-0.3, 0.0, -0.395]]) }] },
    Hang { thing: "lantern/wall_nets", holds: &[Hold { by: &["kit/shophouse/side_*"], reach: 0.03, at: Points(&[[-1.25, 0.0, 0.0], [0.0, 0.0, 0.0], [1.25, 0.0, 0.0], [-0.8, 0.5, 0.0], [0.8, 0.5, 0.0]]) }] },
    // the twelve lines: one end each in a block of the mast's wheel, the foot of the post at the other end on a ridge or in a yard
    Hang { thing: "lantern/fan_lines", holds: &[
        Hold { by: &["lantern/mast"], reach: 0.15, at: Points(&[
            [0.0, 31.9, -4.43], [-2.04, 31.9, -3.79], [-2.7, 31.9, -3.2], [-3.43, 31.9, -1.86], [3.25, 31.9, -2.36], [2.83, 31.9, -3.05],
            [1.48, 31.9, -4.11], [-0.75, 31.9, -4.35], [2.98, 31.9, -2.83], [1.91, 31.9, -3.88], [-0.32, 31.9, -4.42], [-0.54, 31.9, -4.39]]) },
        Hold { by: &["*"], reach: 0.30, at: Points(&[
            [0.0, 18.7, -75.0], [-55.0, 10.7, -80.0], [-45.0, -0.2, -40.0], [-48.0, 10.7, -15.0], [57.5, 14.8, -27.5], [112.0, -0.25, -88.0],
            [45.0, 10.7, -100.0], [-30.0, 18.7, -140.0], [25.0, 10.9, -17.5], [50.0, 10.7, -80.0], [-15.0, 27.7, -170.0], [-15.0, 10.7, -100.0]]) }] },
    Hang { thing: "lantern/fan", holds: &[Hold { by: &["lantern/fan_lines"], reach: 0.10, at: EveryPiece }] },
];

fn is(name: &str, pattern: &str) -> bool {
    pattern.strip_suffix('*').map_or(name == pattern, |start| name.starts_with(start))
}

/// The row for this mesh, if it is made to hang.
pub fn row(name: &str) -> Option<&'static Hang> {
    HANGS.iter().find(|h| is(name, h.thing))
}

/// What the check needs to know about an island.
pub struct Place<'a> {
    pub objects: &'a [WorldObject],
    pub reg: &'a MeshRegistry,
    pub ground: &'a (dyn Fn(f32, f32) -> f32 + Sync),
}

/// What came out for one object.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    /// The loosest fastening: metres to the nearest carrier (`f32::MAX` without one).
    pub furthest: f32,
    /// The fastenings out of reach: where in the world, and how far from a carrier (or from the thing itself: then the row does not fit its mesh).
    pub loose: Vec<(Vec3, f32)>,
    /// Control: how far beyond its reach the bluntest fastening has to be pulled before that is noticed, one of `PULLS`; `f32::MAX` if never.
    pub pull: f32,
}

impl Verdict {
    /// Every fastening within its reach?
    pub fn held(&self) -> bool { self.loose.is_empty() }
    /// Is this check able to fail at all?
    pub fn sees(&self) -> bool { self.pull < f32::MAX }
}

impl Place<'_> {
    pub fn judge(&self, h: &Hang, o: &WorldObject) -> Verdict {
        let mut v = Verdict { furthest: 0.0, loose: vec![], pull: 0.0 };
        for hold in h.holds {
            for corners in self.fastenings(hold, o) {
                let carriers = self.carriers(hold, o, corners[0]);
                let gap = |off: Vec3| corners.iter().map(|p| self.gap(hold, &carriers, *p + off)).fold(f32::MAX, f32::min);
                let g = gap(Vec3::ZERO);
                v.furthest = v.furthest.max(g);
                if g > hold.reach { v.loose.push((corners[0], g)) }
                if matches!(hold.at, Points(_)) {
                    let own = to_mesh(corners[0], self.reg.asset(o.mesh), o);
                    if own > OWN { v.loose.push((corners[0], own)) }
                }
                let noticed = PULLS.iter().find(|m| [Vec3::Y, Vec3::X, Vec3::Z, -Vec3::Y, -Vec3::X, -Vec3::Z].iter().any(|d| gap(*d * (hold.reach + **m)) > hold.reach));
                v.pull = v.pull.max(noticed.copied().unwrap_or(f32::MAX));
            }
        }
        v
    }

    /// The fastenings in world space. Each is a set of points of which one has to touch.
    fn fastenings(&self, hold: &Hold, o: &WorldObject) -> Vec<Vec<Vec3>> {
        let world = |p: Vec3| o.pos + o.rot * p * o.scale;
        match hold.at {
            Points(list) => list.iter().map(|p| vec![world(Vec3::from(*p))]).collect(),
            EveryPiece => pieces(&self.reg.asset(o.mesh).lods[0]).into_iter().map(|c| c.into_iter().map(world).collect()).collect(),
        }
    }

    /// Objects that may carry `o` near `p`.
    fn carriers(&self, hold: &Hold, o: &WorldObject, p: Vec3) -> Vec<&WorldObject> {
        self.objects.iter().filter(|c| {
            if std::ptr::eq(*c, o) { return false }
            let m = self.reg.asset(c.mesh);
            let size = m.min.abs().max(m.max.abs()).length() * c.scale;
            c.pos.distance(p) < size + 3.0 && hold.by.iter().any(|b| is(&m.name, b))
        }).collect()
    }

    fn gap(&self, hold: &Hold, carriers: &[&WorldObject], p: Vec3) -> f32 {
        let ground = if hold.by.contains(&"*") { (p.y - (self.ground)(p.x, p.z)).abs() } else { f32::MAX };
        carriers.iter().map(|c| to_mesh(p, self.reg.asset(c.mesh), c)).fold(ground, f32::min)
    }
}

/// Distance from `p` to the triangle `t`.
fn to_triangle(p: Vec3, t: [Vec3; 3]) -> f32 {
    let n = (t[1] - t[0]).cross(t[2] - t[0]);
    let above = (0..3).all(|k| (t[(k + 1) % 3] - t[k]).cross(p - t[k]).dot(n) >= 0.0);
    if above && n.length_squared() > 1e-12 {
        return (p - t[0]).dot(n.normalize()).abs();
    }
    (0..3).map(|k| {
        let (a, side) = (t[k], t[(k + 1) % 3] - t[k]);
        let along = ((p - a).dot(side) / side.length_squared().max(1e-12)).clamp(0.0, 1.0);
        p.distance(a + side * along)
    }).fold(f32::MAX, f32::min)
}

/// Distance from `p` to the surface of a placed mesh.
fn to_mesh(p: Vec3, m: &MeshAsset, o: &WorldObject) -> f32 {
    let own = o.rot.inverse() * (p - o.pos) / o.scale;
    let l = &m.lods[0];
    let at = |i: u32| Vec3::from(l.verts[i as usize].pos);
    l.idx.chunks_exact(3).map(|t| to_triangle(own, [at(t[0]), at(t[1]), at(t[2])])).fold(f32::MAX, f32::min) * o.scale
}

/// The corners of every separate piece of a mesh. Parts whose boxes touch belong together (a lantern is a body, two caps and a rod).
fn pieces(m: &MeshData) -> Vec<Vec<Vec3>> {
    struct Piece { lo: Vec3, hi: Vec3, corners: Vec<Vec3> }
    let mut out: Vec<Piece> = vec![];
    for t in m.idx.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos));
        let mut new = Piece { lo: c[0].min(c[1]).min(c[2]) - 0.01, hi: c[0].max(c[1]).max(c[2]) + 0.01, corners: c.to_vec() };
        // swallow what it touches until nothing more does
        while let Some(k) = out.iter().position(|q| q.lo.cmple(new.hi).all() && new.lo.cmple(q.hi).all()) {
            let q = out.swap_remove(k);
            new.lo = new.lo.min(q.lo);
            new.hi = new.hi.max(q.hi);
            new.corners.extend(q.corners);
        }
        out.push(new);
    }
    out.into_iter().map(|p| p.corners).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const ON_BEAM: Hang = Hang { thing: "lamp", holds: &[Hold { by: &["beam*"], reach: 0.05, at: Points(&[[0.0, 1.0, 0.0]]) }] };
    const STRING: Hang = Hang { thing: "string", holds: &[Hold { by: &["beam*"], reach: 0.05, at: EveryPiece }] };

    fn slab(lo: Vec3, hi: Vec3) -> MeshData {
        let mut m = MeshData::new();
        for (a, b, c, d) in [(lo, vec3(hi.x, lo.y, lo.z), vec3(hi.x, lo.y, hi.z), vec3(lo.x, lo.y, hi.z)), (vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y, lo.z), hi, vec3(lo.x, hi.y, hi.z))] {
            let o = m.verts.len() as u32;
            m.verts.extend([a, b, c, d].map(|p| Vertex::new(p, Vec3::Y, Vec2::ZERO)));
            m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
        }
        m
    }

    fn thing(reg: &MeshRegistry, name: &str, pos: Vec3) -> WorldObject {
        WorldObject { mesh: reg.get(name).unwrap(), pos, rot: Quat::from_rotation_y(0.4), scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: false }
    }

    fn registry() -> MeshRegistry {
        let mut reg = MeshRegistry::new();
        let mut two = slab(vec3(-3.0, 0.985, -0.1), vec3(-2.8, 1.0, 0.1));
        let far = slab(vec3(2.8, 0.985, -0.1), vec3(3.0, 1.0, 0.1));
        let o = two.verts.len() as u32;
        two.verts.extend(far.verts);
        two.idx.extend(far.idx.iter().map(|i| i + o));
        for (name, m) in [("lamp", slab(vec3(-0.2, 0.0, -0.2), vec3(0.2, 0.9, 0.2))), ("beam_long", slab(vec3(-4.0, 0.0, -0.3), vec3(4.0, 0.05, 0.3))), ("string", two)] {
            reg.add_lods(name, vec![(m, 100.0)], vec![]);
        }
        reg
    }

    fn judge(h: &Hang, name: &str, beam: Option<Vec3>) -> Verdict {
        let reg = registry();
        let mut objects = vec![thing(&reg, name, Vec3::ZERO)];
        objects.extend(beam.map(|p| thing(&reg, "beam_long", p)));
        Place { objects: &objects, reg: &reg, ground: &|_, _| 0.0 }.judge(h, &objects[0])
    }

    #[test] fn a_lamp_under_its_beam_is_held() {
        let v = judge(&ON_BEAM, "lamp", Some(vec3(0.0, 1.0, 0.0)));
        assert!(v.held() && v.sees(), "{v:?}");
    }
    #[test] fn a_lamp_too_far_from_its_beam_floats() {
        assert!(!judge(&ON_BEAM, "lamp", Some(vec3(0.0, 1.3, 0.0))).held());
    }
    #[test] fn a_lamp_without_a_beam_floats() {
        assert_eq!(judge(&ON_BEAM, "lamp", None).furthest, f32::MAX);
    }
    #[test] fn a_row_that_does_not_fit_its_mesh_fails() {
        const OLD: Hang = Hang { thing: "lamp", holds: &[Hold { by: &["beam*"], reach: 0.05, at: Points(&[[0.0, 1.5, 0.0]]) }] };
        assert!(!judge(&OLD, "lamp", Some(vec3(0.0, 1.5, 0.0))).held());
    }
    #[test] fn one_loose_piece_is_enough_to_fail() {
        assert!(judge(&STRING, "string", Some(vec3(0.0, 1.0, 0.0))).held());
        assert!(!judge(&STRING, "string", Some(vec3(-2.0, 1.0, 0.9))).held());
    }
}
