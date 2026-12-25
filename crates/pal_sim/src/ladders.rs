//! Ladder paths in the local frames of the corresponding prop meshes.
use pal_core::*;
use pal_move::Ladder;

pub(crate) fn register(out: &mut Vec<Ladder>, object: usize, o: &WorldObject, mesh: &str) {
    let mut add = |bottom: Vec3, top: Vec3, inward: Vec3, exit: f32| {
        let world = |p: Vec3| o.pos + o.rot * (p * o.scale);
        out.push(Ladder { object, bottom: world(bottom), top: world(top), inward: o.rot * inward, exit: exit * o.scale });
    };
    match mesh {
        // Amber rails follow the leaning legs. The ground pad is 40 cm below the tower origin.
        "high/cable_tower" => add(vec3(0., -0.4, 3.), vec3(0., 9.45, 1.97), -Vec3::Z, 1.),
        "clutter/silo" => add(vec3(3.45, 0., 0.), vec3(3.45, 12.12, 0.), -Vec3::X, 0.87),
        "clutter/windpump" => add(vec3(0., 0., 1.48), vec3(0., 6.9, 1.27), -Vec3::Z, 0.5),
        "plain/flood_mast" => add(vec3(0., 0., 0.91), vec3(0., 8.25, 1.07), -Vec3::Z, 0.7),
        "plain/fuel_store" => {
            // The gap between neighbouring tanks narrows to 60 cm. Reach
            // the inner rails from either side without squeezing through.
            for x in [-2., 2.] { for z in [-0.62, 0.62] {
                add(vec3(x, 0., z), vec3(x, 3.2, z), -Vec3::X, 0.8)
            } }
            add(vec3(6.2, 0., 0.), vec3(6.2, 3.2, 0.), -Vec3::X, 0.8)
        },
        // The barn ladder ends against a wall, without a platform.
        "farm/wall_ladder" => add(vec3(0., 0., -0.95), vec3(0., 4.9, 0.36), Vec3::Z, 0.),
        "clutter/pontoon" => add(vec3(0., -1.1, -2.), vec3(0., 0.4, -2.), Vec3::Z, 0.83),
        "clutter/raft_slide" => add(vec3(-1.475, -1.1, 3.34), vec3(-1.475, 0.43, 3.34), -Vec3::Z, 0.86),
        "south/quay_wall" => add(vec3(0., -4.65, -1.06), vec3(0., 0.03, -1.06), Vec3::Z, 0.85),
        "clutter/slide" => add(vec3(0., 0., 2.76), vec3(0., 1.84, 2.15), -Vec3::Z, 0.85),
        "high/watch_bunk" => add(vec3(0.74, 0., -1.05), vec3(0.74, 1.96, -0.9), Vec3::Z, 0.69),
        "clutter/lookout_chair" => add(vec3(0., 0., -1.45), vec3(0., 1.94, -0.93), Vec3::Z, 0.72),
        _ => {}
    }
}
