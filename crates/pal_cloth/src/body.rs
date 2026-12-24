//! Capsules that stand for the body. Fitted to the outfit's own mesh, so a broad coat or a thin sleeve needs no hand-made numbers.
use glam::*;
use pal_core::{skeleton::*, MeshData};

/// Tapered capsule fixed to a joint, in bind-pose model space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capsule { pub joint: u8, pub a: Vec3, pub b: Vec3, pub ra: f32, pub rb: f32, /// a pouch or tool worn on the outside: only cloth that lists `GEAR` in `touch` meets it
    pub gear: bool }
impl Capsule { /// Something worn on the outside.
    pub const fn gear(joint: J, a: Vec3, b: Vec3, r: f32) -> Capsule { Capsule { joint: joint as u8, a, b, ra: r, rb: r, gear: true } } }
/// `Cloth::touch` bit for `Capsule::gear`.
pub const GEAR: u64 = 1 << 62;
/// Bit mask for `Cloth::touch`.
pub fn mask(j: &[J]) -> u64 { j.iter().fold(0, |m, j| m | 1 << (*j as u8)) }
pub const LEGS: u64 = 1 << J::ThighL as u64 | 1 << J::ShinL as u64 | 1 << J::ThighR as u64 | 1 << J::ShinR as u64;
pub const ARMS: u64 = 1 << J::ClavL as u64 | 1 << J::UpArmL as u64 | 1 << J::ForeArmL as u64 | 1 << J::HandL as u64 | 1 << J::ClavR as u64 | 1 << J::UpArmR as u64 | 1 << J::ForeArmR as u64 | 1 << J::HandR as u64;
pub const TRUNK: u64 = 1 << J::Hips as u64 | 1 << J::Spine as u64 | 1 << J::Chest as u64 | 1 << J::Neck as u64;

fn pct(v: &mut [f32], p: f32) -> Option<f32> { if v.len() < 6 { return None } v.sort_by(f32::total_cmp); Some(v[((v.len() - 1) as f32 * p) as usize]) }
fn bp(j: J) -> Vec3 { JOINTS[j as usize].2 }
/// Fit to a skinned outfit in the shared bind pose. `skip` drops triangles' vertices that are not body (packs, poles): return true to ignore.
pub fn fit(m: &MeshData, skip: impl Fn(Vec3) -> bool) -> Vec<Capsule> {
    use J::*; let mut o = vec![]; let own = |i: usize, set: &[J]| m.skin.get(i).is_some_and(|s| { let w: u32 = (0..4).filter(|k| set.iter().any(|j| *j as u8 == s.joints[*k])).map(|k| s.weights[k] as u32).sum(); w > 140 });
    // trunk: horizontal capsules fitted to slices
    const ARM: [J; 14] = [ClavL, UpArmL, ForeArmL, HandL, FingersL, Fingers2L, ThumbL, ClavR, UpArmR, ForeArmR, HandR, FingersR, Fingers2R, ThumbR];
    for (y, j, hw, hf, hb) in [(0.90f32, Hips, 0.17f32, 0.13f32, 0.14f32), (0.985, Hips, 0.165, 0.125, 0.13), (1.07, Spine, 0.15, 0.115, 0.11), (1.16, Spine, 0.15, 0.12, 0.11), (1.25, Chest, 0.16, 0.13, 0.12), (1.34, Chest, 0.165, 0.13, 0.13), (1.42, Chest, 0.13, 0.11, 0.115)] {
        let (mut x, mut f, mut b) = (vec![], vec![], vec![]); for (i, v) in m.verts.iter().enumerate() { let p = v.p(); if (p.y - y).abs() > 0.03 || p.x.abs() > 0.27 || skip(p) || own(i, &ARM) { continue } x.push(p.x.abs()); if p.x.abs() < 0.10 { if p.z < 0.0 { f.push(-p.z) } else { b.push(p.z) } } }
        let (w, f, b) = (pct(&mut x, 0.93).unwrap_or(hw), pct(&mut f, 0.7).unwrap_or(hf), pct(&mut b, 0.7).unwrap_or(hb)); let r = ((f + b) * 0.5).clamp(0.05, 0.2); let e = (w - r).max(0.01); let z = (b - f) * 0.5; o.push(Capsule { joint: j as u8, a: vec3(-e, y, z), b: vec3(e, y, z), ra: r, rb: r, gear: false });
    }
    o.push(Capsule { joint: Neck as u8, a: bp(Neck) - Vec3::Y * 0.02, b: bp(Head) + Vec3::Y * 0.02, ra: 0.062, rb: 0.058, gear: false }); o.push(Capsule { joint: Head as u8, a: vec3(0.0, 1.67, 0.0), b: vec3(0.0, 1.74, 0.0), ra: 0.098, rb: 0.10, gear: false });
    // limbs: radius near each end from the vertices that follow that joint
    let mut limb = |j: J, a: Vec3, b: Vec3, ra: f32, rb: f32, set: &[J], q: f32| { let d = b - a; let l2 = d.length_squared(); let (mut va, mut vb) = (vec![], vec![]);
        for (i, v) in m.verts.iter().enumerate() { let p = v.p(); if skip(p) || !own(i, set) { continue } let t = (p - a).dot(d) / l2; if !(-0.05..=1.05).contains(&t) { continue } let r = p.distance(a + d * t); if r > 0.16 { continue } if t < 0.4 { va.push(r) } if t > 0.6 { vb.push(r) } }
        o.push(Capsule { joint: j as u8, a, b, ra: pct(&mut va, q).unwrap_or(ra).min(ra * 1.4), rb: pct(&mut vb, q).unwrap_or(rb).min(rb * 1.4), gear: false }) };
    for (cl, ua, fa, ha, fi, th, sh, ft) in [(ClavL, UpArmL, ForeArmL, HandL, FingersL, ThighL, ShinL, FootL), (ClavR, UpArmR, ForeArmR, HandR, FingersR, ThighR, ShinR, FootR)] {
        limb(cl, bp(Chest).lerp(bp(ua), 0.35) + Vec3::Y * 0.10, bp(ua), 0.065, 0.075, &[cl, Chest], 0.62); limb(ua, bp(ua), bp(fa), 0.095, 0.098, &[ua, cl], 0.62); limb(fa, bp(fa), bp(ha), 0.098, 0.050, &[fa], 0.62); limb(ha, bp(ha), bp(fi) + (bp(fi) - bp(ha)) * 0.9, 0.055, 0.050, &[ha, fi], 0.62);
        limb(th, bp(th) - Vec3::Y * 0.04, bp(sh), 0.095, 0.070, &[th], 0.92); limb(sh, bp(sh), bp(ft), 0.070, 0.055, &[sh], 0.62);
    }
    o
}
