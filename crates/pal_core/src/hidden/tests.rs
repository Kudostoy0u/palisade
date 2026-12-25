//! Small worlds made of brick panels: what is hidden, what is not, and what a broken panel changes.
use super::*;
use crate::material::Mat;
use crate::mesh::{bbox, MeshData};
use crate::phys::HeightField;
use crate::{MeshAsset, Shape};

/// A mesh of boxes; its colliders may say something else than what is drawn.
fn mesh(drawn: &[(Vec3, Vec3)], shapes: &[(Vec3, Vec3)]) -> MeshAsset {
    let mut data = MeshData::default();
    for (middle, size) in drawn {
        data.append(&bbox(*size, 0.0, 1).paint(Mat::Brick, [200, 90, 70]).at(*middle));
    }
    let shapes = shapes.iter().map(|(middle, size)| Shape::boxy(*middle, *size)).collect();
    let mut reg = crate::MeshRegistry::new();
    let id = reg.add("test", data, shapes);
    reg.meshes.swap_remove(id.0 as usize)
}

/// Is a ball of half a metre, ten metres behind the wall, hidden from an eye six metres in front of it?
fn hides(walls: &Walls, eye: Vec3, ball: Vec3) -> bool {
    let mut hidden = Hidden::default();
    let rot = Quat::from_rotation_arc(Vec3::NEG_Z, (ball - eye).normalize());
    hidden.look(walls, (&Hills::default(), 0.0), eye, rot, vec2(0.83, 0.52), 1.0, None);
    hidden.hides(ball, Vec3::splat(0.5), 0.0)
}

const PANEL: (Vec3, Vec3) = (vec3(0.0, 2.0, 0.0), vec3(5.0, 4.0, 0.3));
const EYE: Vec3 = vec3(0.0, 2.0, 6.0);
const BALL: Vec3 = vec3(0.0, 2.0, -10.0);

fn row(faces: &[Face]) -> Walls {
    let at = |k: u32| vec3(k as f32 * 5.0 - 10.0, 0.0, 0.0);
    Walls::new((0..5).map(|k| (k, faces, at(k), Quat::IDENTITY, 1.0)))
}

#[test]
fn a_solid_wall_hides_from_both_sides() {
    let faces = solid_faces(&mesh(&[PANEL], &[PANEL]));
    assert_eq!(faces.len(), 2);
    let walls = row(&faces);
    assert!(hides(&walls, EYE, BALL));
    assert!(hides(&walls, vec3(0.0, 2.0, -6.0), vec3(0.0, 2.0, 10.0)));
    assert!(!hides(&walls, EYE, vec3(0.0, 9.0, -10.0)), "it looks over the wall");
    assert!(!hides(&walls, EYE, vec3(0.0, 2.0, 2.0)), "it stands in front of the wall");
}

#[test]
fn a_window_that_no_collider_mentions_stays_open() {
    let drawn = [
        (vec3(-1.75, 2.0, 0.0), vec3(1.5, 4.0, 0.3)),
        (vec3(1.75, 2.0, 0.0), vec3(1.5, 4.0, 0.3)),
        (vec3(0.0, 0.5, 0.0), vec3(2.0, 1.0, 0.3)),
        (vec3(0.0, 3.5, 0.0), vec3(2.0, 1.0, 0.3)),
    ];
    let walls = row(&solid_faces(&mesh(&drawn, &[PANEL])));
    assert!(!hides(&walls, EYE, BALL));
}

#[test]
fn a_broken_panel_opens_the_view_and_a_mended_one_closes_it() {
    let mut walls = row(&solid_faces(&mesh(&[PANEL], &[PANEL])));
    walls.set_visible(2, false);
    assert!(!hides(&walls, EYE, BALL));
    walls.show_all();
    assert!(hides(&walls, EYE, BALL));
}

#[test]
fn next_to_a_broken_panel_the_others_still_hide() {
    let faces = solid_faces(&mesh(&[PANEL], &[PANEL]));
    let at = |k: u32| vec3(k as f32 * 5.0 - 10.0, 0.0, 0.0);
    let mut walls = Walls::new((0..5).map(|k| (k, &faces[..], at(k), Quat::IDENTITY, 1.0)));
    walls.set_visible(0, false);
    assert!(hides(&walls, EYE, BALL), "the hole is ten metres to the side");
    walls.set_visible(2, false);
    walls.set_visible(2, true);
    assert!(!hides(&walls, EYE, BALL), "what stands again hides nothing before the next match");
    walls.show_all();
    assert!(hides(&walls, EYE, BALL));
}

#[test]
fn a_joint_of_two_centimetres_stays_open() {
    let faces = solid_faces(&mesh(&[PANEL], &[PANEL]));
    let at = |k: u32| vec3(k as f32 * 5.02 - 2.51, 0.0, 0.0);
    let walls = Walls::new((0..2).map(|k| (k, &faces[..], at(k), Quat::IDENTITY, 1.0)));
    assert!(!hides(&walls, EYE, BALL));
}

#[test]
fn faces_come_back_from_the_file_and_a_changed_mesh_has_none() {
    let mut reg = crate::MeshRegistry::new();
    let solid = mesh(&[PANEL], &[PANEL]);
    reg.add("wall", solid.lods[0].clone(), solid.shapes.clone());
    let faces = vec![solid_faces(&reg.meshes[0])];
    let path = std::env::temp_dir().join(format!("pal_hidden_{}.bin", std::process::id()));
    save(&faces, &reg, &path).expect("write");
    let back = load(&reg, &path).expect("read");
    assert_eq!(back[0].len(), faces[0].len());
    assert_eq!(back[0][0].hi, faces[0][0].hi);
    reg.meshes[0].shapes.clear();
    assert!(load(&reg, &path).expect("read")[0].is_empty());
    std::fs::remove_file(&path).expect("remove");
    assert!(load(&reg, &path).is_none());
}

/// Flat ground with a ridge, 20 metres high and 40 wide, across the way 100 metres north of the middle.
fn ridge() -> HeightField {
    let mut field = HeightField::flat(513, 1.0, 0.0);
    for y in 0..field.n {
        let away = (field.origin.y + y as f32 + 100.0).abs();
        field.h[y * field.n..(y + 1) * field.n].fill((20.0 - away).max(0.0));
    }
    field
}

#[test]
fn a_ridge_hides_what_is_behind_and_below_it() {
    let hills = Hills::new(&ridge(), 83.2);
    let hides = |eye: Vec3, box_at: Vec3, yaw: f32| {
        let mut hidden = Hidden::default();
        let ground = if eye.y < 0.0 { 0.0 } else { eye.y - 2.0 };
        let view = (Quat::from_rotation_y(yaw), vec2(0.83, 0.52));
        hidden.look(&Walls::default(), (&hills, ground), eye, view.0, view.1, 1.0, None);
        hidden.hides(box_at, Vec3::ONE, 0.0)
    };
    let eye = vec3(0.0, 2.0, 0.0);
    assert!(hides(eye, vec3(0.0, 1.0, -180.0), 0.0));
    assert!(hides(eye, vec3(30.0, 1.0, -180.0), 0.4), "also at the side and with the view turned");
    assert!(hides(eye, vec3(0.0, 24.0, -180.0), 0.0), "just under the line over the ridge");
    assert!(!hides(eye, vec3(0.0, 40.0, -180.0), 0.0), "above the line over the ridge");
    assert!(!hides(eye, vec3(0.0, 1.0, -60.0), 0.0), "in front of the ridge");
    assert!(!hides(vec3(0.0, 60.0, 0.0), vec3(0.0, 1.0, -180.0), 0.0), "from the air");
    assert!(!hides(vec3(0.0, -1.0, 0.0), vec3(0.0, 1.0, -180.0), 0.0), "from below the ground");
}
