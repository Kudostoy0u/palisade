//! Runtime variants of existing models. Keep the source meshes and their
//! baked skins intact. Both pickup and moving parts get the same finish.
use pal_core::*;

pub(super) fn source(k: ItemKind) -> ItemKind {
    match k {
        ItemKind::Revolver => ItemKind::BullpupRifle,
        _ => k,
    }
}

pub(super) fn model(k: ItemKind) -> &'static str {
    match k {
        ItemKind::Revolver => "gear/thermal_ar",
        ItemKind::HeavyPistol => "gear/black_pistol",
        _ => k.mesh_name(),
    }
}

// The thermal imager straddles the existing tube, with the front and
// rear glass left exposed. Z decreases towards the muzzle.
fn imager(m: &mut MeshData, detail: bool) {
    let mut add = |pos, size, bevel, color| {
        let part = mesh::bbox(size, if detail { bevel } else { 0.0 }, 1)
            .paint(Mat::GunPolymer, color)
            .transform(Mat4::from_translation(pos));
        m.append(&part);
    };
    add(vec3(0., 0.154, -0.047), vec3(0.052, 0.046, 0.122), 0.009, [35, 41, 51]);
    if !detail { return }
    for side in [-1., 1.] {
        add(vec3(side * 0.026, 0.154, -0.047), vec3(0.005, 0.025, 0.078), 0.002, [67, 78, 88]);
        for z in [-0.072, -0.062, -0.052] {
            add(vec3(side * 0.0285, 0.154, z), vec3(0.002, 0.014, 0.005), 0.0008, [19, 23, 29]);
        }
        add(vec3(side * 0.0285, 0.154, -0.022), vec3(0.002, 0.007, 0.014), 0.0008, [250, 100, 32]);
    }
}

pub(super) fn register(reg: &mut MeshRegistry) {
    for k in [ItemKind::HeavyPistol, ItemKind::Revolver] {
        let Some(gun) = pal_gear::guns::parts::gun(source(k).mesh_name()) else { continue };
        for &(name, _) in gun.entries {
            let Some(id) = reg.get(name) else { continue };
            let suffix = &name[gun.mesh.len()..];
            let asset = reg.asset(id);
            let mut lods: Vec<_> = asset.lods.iter().cloned().zip(asset.lod_dist.iter().copied()).collect();
            for (level, (m, _)) in lods.iter_mut().enumerate() {
                for v in &mut m.verts {
                    let [r, g, b, a] = v.col;
                    if k == ItemKind::HeavyPistol {
                        // Black oxide with lighter machined edges and pins.
                        v.col = [r / 2, g / 2, (u16::from(b) * 3 / 5) as u8, a];
                    } else if v.pos[1] > 0.136 && b > r && b - r > 22 {
                        v.col = [255, 90, 28, a];
                        v.emis = 42;
                    } else if g > b && r > b {
                        v.col = [b, g, g.saturating_add(14), a];
                    }
                }
                if k == ItemKind::Revolver && matches!(suffix, "" | "_body") {
                    imager(m, level == 0);
                }
            }
            reg.add_lods(&format!("{}{suffix}", model(k)), lods, vec![]);
        }
    }
}

/// Remap every size, including the kill feed, on both existing and new atlases.
pub(super) fn icons(im: &mut Image) {
    use item_atlas::{feed, portrait, small};
    for cell in [portrait, feed, small] {
        let [sx, sy, w, h] = cell(ItemKind::BullpupRifle);
        let [tx, ty, ..] = cell(ItemKind::Revolver);
        let [px, py, ..] = cell(ItemKind::HeavyPistol);
        for y in 0..h {
            for x in 0..w {
                let index = |u, v| ((v + y) * im.w + u + x) as usize;
                let mut thermal = im.px[index(sx, sy)];
                if w == item_atlas::CELL {
                    let [r, g, b, a] = thermal;
                    if g > b && r > b { thermal = [b, g, g.saturating_add(14), a] }
                    let pistol = &mut im.px[index(px, py)];
                    for c in &mut pistol[..3] { *c = (*c as u16 * 2 / 3) as u8 }
                }
                im.px[index(tx, ty)] = thermal;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finishes_cover_pickups_and_reload_parts_without_overwriting_sources() {
        let mut reg = MeshRegistry::new();
        for k in [ItemKind::HeavyPistol, ItemKind::BullpupRifle] {
            let g = pal_gear::guns::parts::gun(k.mesh_name()).expect("source gun");
            for &(name, _) in g.entries {
                reg.add(name, mesh::bbox(Vec3::splat(0.02), 0.0, 1).paint(Mat::GunMetal, [70, 70, 70]), vec![]);
            }
        }
        register(&mut reg);
        for k in [ItemKind::HeavyPistol, ItemKind::Revolver] {
            let gun = super::super::gun_meshes(k, &reg).expect("complete animation rig");
            let original = reg.asset(reg.get(source(k).mesh_name()).unwrap());
            assert_eq!(original.lods[0].verts[0].col[0], 70);
            for id in [reg.get(model(k)).unwrap(), gun.body] {
                let mesh = &reg.asset(id).lods[0];
                if k == ItemKind::HeavyPistol {
                    assert_eq!(mesh.verts[0].col[0], 35);
                } else {
                    assert!(mesh.bounds().1.y > 0.17);
                    assert_eq!(gun.rig.left, pal_gear::sockets(ItemKind::BullpupRifle).left_hand);
                }
            }
        }
    }
}
