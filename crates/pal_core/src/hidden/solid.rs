//! Finds the parts of a mesh that stop every look, and keeps them in a file. See the module above for the
//! whole picture.
use crate::material::{MATS, M_CUTOUT, M_GLASS};
use crate::math::Rng;
use crate::{MeshAsset, MeshData, MeshRegistry, Shape};
use glam::*;
use std::path::Path;

/// Part of the name of the saved file. Raise it when [`solid_faces`] answers differently.
pub const VERSION: u32 = 2;

/// Side of the squares in which a face is tested, metres.
const CELL: f32 = 0.25;
/// Rays per square and distance version of the mesh.
const RAYS: usize = 64;
/// Faces smaller than this hide next to nothing: shorter side in metres, area in square metres.
const MIN_SIDE: f32 = 0.5;
const MIN_AREA: f32 = 1.0;
/// A drawn surface may lie this far outside its collider, metres.
pub(super) const SKIN: f32 = 0.12;

/// A rectangle in the middle of something solid, looked at from the side `n` points to. Coordinates along
/// `u` and `v`.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub n: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    /// Position of the plane along `n`.
    pub offset: f32,
    pub lo: Vec2,
    pub hi: Vec2,
    /// From this plane to the surface, metres.
    pub half: f32,
    /// Farther away the mesh may be drawn in a version that is not solid, or not at all, metres.
    pub reach: f32,
    /// Farthest point of the face from the middle of the mesh, metres: the renderer measures its distance
    /// from there.
    pub away: f32,
}

/// Opaque triangles that do not move in the wind.
struct Solid {
    tris: Vec<[Vec3; 3]>,
}

impl Solid {
    fn new(mesh: &MeshData) -> Solid {
        let opaque = |i: u32| {
            let v = mesh.verts.get(i as usize)?;
            let flags = MATS.get(v.mat as usize).map_or(M_GLASS, |m| m.flags);
            (v.wind == 0 && flags & (M_CUTOUT | M_GLASS) == 0).then(|| v.p())
        };
        let corners = |t: &[u32]| Some([opaque(t[0])?, opaque(t[1])?, opaque(t[2])?]);
        let tris = mesh.idx.chunks_exact(3).filter_map(corners);
        Solid { tris: tris.collect() }
    }

    /// Only the triangles that touch the box `lo..hi`, sorted into the squares of `face`.
    fn near(&self, lo: Vec3, hi: Vec3, face: &Face) -> Near {
        let from = face.lo - Near::EDGE;
        let size = ((face.hi + Near::EDGE - from) / CELL).ceil().as_ivec2();
        let squares = vec![vec![]; (size.x * size.y) as usize];
        let mut near = Near { u: face.u, v: face.v, from, size, squares };
        for t in &self.tris {
            let (a, b) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            if a.cmpgt(hi).any() || b.cmplt(lo).any() {
                continue;
            }
            let flat = t.map(|p| vec2(p.dot(face.u), p.dot(face.v)));
            let first = near.square(flat[0].min(flat[1]).min(flat[2]) - 1e-3).max(IVec2::ZERO);
            let last = near.square(flat[0].max(flat[1]).max(flat[2]) + 1e-3).min(size - 1);
            for y in first.y..=last.y {
                for x in first.x..=last.x {
                    near.squares[(y * size.x + x) as usize].push(*t);
                }
            }
        }
        near
    }
}

/// Triangles around one face, by square of its plane.
struct Near {
    u: Vec3,
    v: Vec3,
    from: Vec2,
    size: IVec2,
    squares: Vec<Vec<[Vec3; 3]>>,
}

impl Near {
    /// Room around the face, metres.
    const EDGE: f32 = CELL;

    fn square(&self, at: Vec2) -> IVec2 {
        ((at - self.from) / CELL).floor().as_ivec2()
    }

    /// Does a triangle whose drawn side looks to the eye (direction `to_eye`) lie within `reach` of `from`?
    /// A look that touches a square only at its corner may be missed; then the face counts as open there,
    /// which is the safe side.
    fn stops(&self, from: Vec3, to_eye: Vec3, reach: f32) -> bool {
        let start = vec2(from.dot(self.u), from.dot(self.v));
        let along = vec2(to_eye.dot(self.u), to_eye.dot(self.v)) * reach;
        let steps = (along.length() / (CELL * 0.4)).ceil().max(1.0) as i32;
        let mut last = IVec2::MIN;
        (0..=steps).any(|k| {
            let q = self.square(start + along * (k as f32 / steps as f32));
            if q == last || q.cmplt(IVec2::ZERO).any() || q.cmpge(self.size).any() {
                return false;
            }
            last = q;
            self.squares[(q.y * self.size.x + q.x) as usize].iter().any(|t| hit(t, from, to_eye, reach))
        })
    }
}

/// Is the drawn side of the triangle met on the way from `from` towards the eye?
fn hit(&[a, b, c]: &[Vec3; 3], from: Vec3, to_eye: Vec3, reach: f32) -> bool {
    let (e1, e2) = (b - a, c - a);
    let facing = e1.cross(e2).dot(to_eye);
    if facing <= 1e-10 {
        return false;
    }
    let s = from - a;
    let x = s.dot(to_eye.cross(e2)) / -facing;
    let q = s.cross(e1);
    let y = to_eye.dot(q) / -facing;
    let t = e2.dot(q) / -facing;
    x >= -1e-4 && y >= -1e-4 && x + y <= 1.0002 && (-0.02..=reach).contains(&t)
}

/// The parts of a mesh's colliders that stop every look, in the mesh's own space.
pub fn solid_faces(mesh: &MeshAsset) -> Vec<Face> {
    let mut rng = Rng::new(print_of(mesh) as u64);
    let levels: Vec<Solid> = mesh.lods.iter().take(5).map(Solid::new).collect();
    let mut faces = vec![];
    for shape in &mesh.shapes {
        let Shape::Box { c: centre, h: half, rot } = *shape else { continue };
        let axes = [rot * Vec3::X, rot * Vec3::Y, rot * Vec3::Z];
        for k in 0..3 {
            let (a, b) = ((k + 1) % 3, (k + 2) % 3);
            let (ha, hb) = (half[a], half[b]);
            // The two edge-on planes of a wall panel hide nothing; a thick block gets all three.
            if ha.min(hb) * 2.0 < MIN_SIDE || ha * hb * 4.0 < MIN_AREA || half[k] > 4.0 * ha.min(hb) {
                continue;
            }
            for n in [axes[k], -axes[k]] {
                let (u, v) = plane_axes(n, axes[a], axes[b]);
                let size = if u.dot(axes[a]).abs() < 0.5 { vec2(hb, ha) } else { vec2(ha, hb) };
                let middle = vec2(centre.dot(u), centre.dot(v));
                let (lo, hi) = (middle - size, middle + size);
                let offset = centre.dot(n);
                let face = Face { n, u, v, offset, lo, hi, half: half[k], reach: 0.0, away: 0.0 };
                test_face(&face, &levels, &mesh.lod_dist, (mesh.min + mesh.max) * 0.5, &mut rng, &mut faces);
            }
        }
    }
    faces
}

/// Tells whether a mesh is still the one its faces were found on.
fn print_of(mesh: &MeshAsset) -> u32 {
    let sizes = mesh.lods.iter().flat_map(|l| [l.verts.len() as u32, l.idx.len() as u32]);
    sizes.fold(mesh.shapes.len() as u32, |h, n| (h ^ n).wrapping_mul(0x0100_0193))
}

/// Writes the faces of all meshes that have some, by name: numbers of meshes may change.
pub fn save(faces: &[Vec<Face>], reg: &MeshRegistry, path: &Path) -> std::io::Result<()> {
    let mut out: Vec<u8> = vec![];
    for (mesh, faces) in reg.meshes.iter().zip(faces).filter(|(_, faces)| !faces.is_empty()) {
        for n in [mesh.name.len() as u32, print_of(mesh), faces.len() as u32] {
            out.extend(n.to_le_bytes());
        }
        out.extend(mesh.name.as_bytes());
        for f in faces {
            let (n, u, v) = (f.n.to_array(), f.u.to_array(), f.v.to_array());
            let rest = [f.offset, f.lo.x, f.lo.y, f.hi.x, f.hi.y, f.half, f.reach, f.away];
            n.iter().chain(&u).chain(&v).chain(&rest).for_each(|x| out.extend(x.to_le_bytes()));
        }
    }
    let part = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&part, out)?;
    std::fs::rename(&part, path)
}

/// Reads what [`save`] wrote: faces by mesh number. A mesh that changed since then has none. `None`: no
/// such file, or damaged.
pub fn load(reg: &MeshRegistry, path: &Path) -> Option<Vec<Vec<Face>>> {
    let data = std::fs::read(path).ok()?;
    let mut rest = &data[..];
    let mut all = vec![vec![]; reg.meshes.len()];
    while !rest.is_empty() {
        let name_len = number(&mut rest)? as usize;
        let (print, count) = (number(&mut rest)?, number(&mut rest)?);
        let name = std::str::from_utf8(rest.get(..name_len)?).ok()?;
        rest = rest.get(name_len..)?;
        let mut faces = vec![];
        for _ in 0..count {
            let mut x = [0.0; 17];
            for x in &mut x {
                *x = f32::from_bits(number(&mut rest)?);
            }
            let at = |k: usize| vec3(x[k], x[k + 1], x[k + 2]);
            let (lo, hi) = (vec2(x[10], x[11]), vec2(x[12], x[13]));
            let (n, u, v) = (at(0), at(3), at(6));
            faces.push(Face { n, u, v, offset: x[9], lo, hi, half: x[14], reach: x[15], away: x[16] });
        }
        if let Some(id) = reg.get(name).filter(|id| print_of(reg.asset(*id)) == print) {
            all[id.0 as usize] = faces;
        }
    }
    Some(all)
}

fn number(rest: &mut &[u8]) -> Option<u32> {
    let (x, after) = rest.split_first_chunk::<4>()?;
    *rest = after;
    Some(u32::from_le_bytes(*x))
}

/// Two directions in the plane of `n`, the same ones for every piece whose edges run the same way.
pub(super) fn plane_axes(n: Vec3, a: Vec3, b: Vec3) -> (Vec3, Vec3) {
    let wish = if n.y.abs() > 0.9 { vec3(1.0, 0.0, 0.013) } else { Vec3::Y.cross(n) };
    let better = |p: &Vec3, q: &Vec3| p.dot(wish).total_cmp(&q.dot(wish));
    let u = [a, -a, b, -b].into_iter().max_by(better).unwrap_or(a);
    (u, n.cross(u))
}

/// Shoots rays through one face for each distance version; what holds becomes one or more rectangles in
/// `out`.
fn test_face(face: &Face, levels: &[Solid], dist: &[f32], centre: Vec3, rng: &mut Rng, out: &mut Vec<Face>) {
    let size = face.hi - face.lo;
    let (nx, ny) = ((size.x / CELL).ceil().max(1.0) as usize, (size.y / CELL).ceil().max(1.0) as usize);
    if nx * ny > 60_000 {
        return;
    }
    let step = size / vec2(nx as f32, ny as f32);
    let at_middle = (face.lo + face.hi) * 0.5;
    let middle = face.u * at_middle.x + face.v * at_middle.y + face.n * face.offset;
    let across = (face.u.abs() * size.x + face.v.abs() * size.y) * 0.5;
    let spread = across + face.n.abs() * face.half + SKIN * 2.0;
    let mut good = vec![true; nx * ny];
    let mut held: Option<(Vec<bool>, f32)> = None;
    for (level, solid) in levels.iter().enumerate() {
        let solid = solid.near(middle - spread, middle + spread, face);
        for k in 0..nx * ny * RAYS {
            let cell = k / RAYS;
            if !good[cell] {
                continue;
            }
            let at = face.lo + vec2((cell % nx) as f32 + rng.f(), (cell / nx) as f32 + rng.f()) * step;
            // Where the look comes through the surface: close by for a steep one, far along the wall for a
            // flat one.
            let along = rng.f().powi(3) * 12.0 * face.half.max(0.05);
            let through = at + Vec2::from_angle(rng.f() * std::f32::consts::TAU) * along;
            if through.cmplt(face.lo).any() || through.cmpgt(face.hi).any() {
                continue;
            }
            let from = face.u * at.x + face.v * at.y + face.n * face.offset;
            let side = through - at;
            let ray = face.u * side.x + face.v * side.y + face.n * face.half;
            let length = ray.length().max(1e-4);
            if !solid.stops(from, ray / length, length * (1.0 + SKIN / face.half.max(0.01))) {
                let q = ((through - face.lo) / step).as_uvec2().min(uvec2(nx as u32 - 1, ny as u32 - 1));
                good[cell] = false;
                good[q.y as usize * nx + q.x as usize] = false;
            }
        }
        if !good.contains(&true) {
            break;
        }
        held = Some((good.clone(), dist.get(level).copied().unwrap_or(f32::MAX)));
    }
    let Some((good, reach)) = held else { return };
    let xs: Vec<f32> = (0..=nx).map(|i| face.lo.x + i as f32 * step.x).collect();
    let ys: Vec<f32> = (0..=ny).map(|j| face.lo.y + j as f32 * step.y).collect();
    // The change to the next version begins at nine tenths of the distance.
    let rect = |(lo, hi): (Vec2, Vec2)| {
        // The renderer measures from the middle of the mesh, not from this rectangle.
        let at = (lo + hi) * 0.5;
        let middle = face.u * at.x + face.v * at.y + face.n * face.offset;
        let away = middle.distance(centre) + lo.distance(hi) * 0.5;
        Face { lo, hi, reach: reach * 0.88, away, ..*face }
    };
    out.extend(largest_rectangles(&good, &xs, &ys).into_iter().map(rect).filter(|f| f.reach - f.away > 5.0));
}

/// Is a rectangle of this size large enough to hide anything?
pub(super) fn worth_having(size: Vec2) -> bool {
    size.min_element() >= MIN_SIDE && size.x * size.y >= MIN_AREA
}

/// Every rectangle of covered cells that cannot grow in any direction and is worth having. They overlap on
/// purpose: where two of them share a corner of a window, no crack stays open between them.
pub(super) fn largest_rectangles(covered: &[bool], xs: &[f32], ys: &[f32]) -> Vec<(Vec2, Vec2)> {
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    let mut found = vec![];
    let mut open = vec![true; nx];
    for top in 0..ny {
        open.fill(true);
        for bottom in top..ny {
            open.iter_mut().zip(&covered[bottom * nx..]).for_each(|(o, c)| *o &= *c);
            if !open.contains(&true) {
                break;
            }
            let mut i = 0;
            while i < nx {
                let first = i;
                while i < nx && open[i] {
                    i += 1;
                }
                if i == first {
                    i += 1;
                    continue;
                }
                let full = |row: usize| (first..i).all(|k| covered[row * nx + k]);
                if (top > 0 && full(top - 1)) || (bottom + 1 < ny && full(bottom + 1)) {
                    continue;
                }
                let (lo, hi) = (vec2(xs[first], ys[top]), vec2(xs[i], ys[bottom + 1]));
                let size = hi - lo;
                if worth_having(size) {
                    found.push((lo, hi));
                }
            }
        }
    }
    found
}

