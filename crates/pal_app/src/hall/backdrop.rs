//! The places behind the lobby, in the order of `BACKDROPS`. The first is a field of the Shoals with the Courier far
//! away, looked for anew on every island; the others are places that World has given (docs/HOME.md).
use super::{camera, Ground};
use crate::assets::Assets;
use pal_core::{math, scene::*, *};

/// Where the lens of the Play page stands and where it looks: x, height, z in metres, yaw in degrees.
struct Outlook {
    eye: Vec3,
    yaw: f32,
}

/// The backdrops after the first; None: not there yet. High above the ground, so no grass is in the way.
const OUTLOOKS: [Option<Outlook>; BACKDROPS.len() - 1] = [
    Some(Outlook { eye: vec3(-370.0, 48.0, 0.0), yaw: -90.8 }),
    Some(Outlook { eye: vec3(675.0, 14.0, 145.0), yaw: 30.7 }),
    Some(Outlook { eye: vec3(-917.0, 12.0, 387.0), yaw: -177.0 }),
    Some(Outlook { eye: vec3(-650.0, 132.7, -555.0), yaw: -123.7 }),
];

/// Lanternmouth among the backdrops.
pub const HARBOUR: u8 = 2;
/// High Camp among the backdrops.
pub const CAMP: u8 = 4;
/// The stage lies so high above the highest ground around it, metres: the view goes over the field, and the nearest
/// seventy metres of it are hidden behind the edge of the stage.
const LIFT: f32 = 4.2;
/// Radius around the player in which the ground must be lower than the discs, metres.
const AROUND: f32 = 6.0;
/// Places that are tried around the island's lobby point, how far apart (metres times the root of their number), and
/// the directions tried at each, radians from the first.
const TRIES: usize = 1600;
const APART: f32 = 8.0;
const TURNS: [f32; 9] = [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9, 1.25, -1.25];
/// Half of what the lens of the Play page sees sideways, radians.
const SIDEWAYS: f32 = 0.25;
/// What stands nearer to the lens than this must end so far below the stage, metres.
const OPEN: f32 = 85.0;
const UNDER: f32 = 0.6;
/// Things lower than this are in nobody's way.
const TALL: f32 = 1.6;
/// The horizon shall lie behind the hips: its height over the lens, radians. Trees and houses stay below the heads.
const HORIZON: f32 = 0.012;
const HEADS: f32 = 0.045;
/// So far to the left and right of the player nothing rises above the horizon, radians.
const BEHIND: f32 = 0.05;
/// Room the Courier needs: radius that must be level, by how much, and radius without trees.
const HULL: (f32, f32, f32) = (7.0, 1.8, 11.0);
/// How far below or above the discs it may stand, metres.
const BELOW: std::ops::Range<f32> = -11.0..-2.0;
const SHORE: f32 = 1.2;
/// Of the Courier everything above this height over the ground must be seen, metres.
const SEEN: f32 = 0.8;
/// How much worse things that rise behind the heads are than a wrong horizon.
const CROWD: f32 = 10.0;
/// The Courier: metres to the right and back as the camera sees it, and how it is turned.
const COURIER: Vec2 = vec2(-15.5, 125.0);
const COURIER_TURN: f32 = 0.95;
/// Angle of its rotors at rest.
const ROTOR: f32 = 0.4;
/// They turn slowly while the engines idle, radians per second.
const IDLE: f32 = 2.2;

/// A place with a wide view: the horizon behind the player's shoulders, nothing tall near by, room for the Courier.
/// The island keeps changing, so the place is looked for and not written down. Without one it is `spot`.
pub fn ground(assets: &Assets, spot: Vec3, yaw: f32) -> Ground {
    let middle = assets.world.lobby;
    let reach = APART * (TRIES as f32).sqrt() + 200.0;
    let tall: Vec<(Vec2, f32, f32)> = assets.world.objects.iter().filter_map(|object| {
        let at = vec2(object.pos.x, object.pos.z);
        let size = assets.reg.asset(object.mesh);
        let high = (size.max.y - size.min.y) * object.scale > TALL;
        let wide = (size.max.x - size.min.x).max(size.max.z - size.min.z) * object.scale * 0.5;
        (high && at.distance(vec2(middle.x, middle.z)) < reach).then_some((at, wide, object.pos.y + size.max.y * object.scale))
    }).collect();
    let terrain = &assets.world.terrain.hf;
    let mut best: Option<(f32, Ground)> = None;
    for step in 0..TRIES {
        let at = Vec2::from_angle(step as f32 * 2.39996) * (step as f32).sqrt() * APART;
        let at = vec2(middle.x + at.x, middle.z + at.y);
        let height = terrain.height(at.x, at.y);
        if height < SHORE {
            continue;
        }
        let floor = lifted(assets, vec3(at.x, height, at.y)).floor;
        for turn in TURNS {
            let ground = Ground { floor, yaw: yaw + turn };
            let Some(cost) = judge(assets, &ground, &tall) else { continue };
            if best.is_none_or(|(least, _)| cost < least) {
                best = Some((cost, ground));
            }
        }
    }
    if best.is_none() {
        crate::warn!("lobby", "no place with a wide view");
    }
    best.map_or_else(|| Ground { yaw, ..lifted(assets, spot) }, |(_, ground)| ground)
}

/// How far the horizon is from where it should be. None: something is in the way.
fn judge(assets: &Assets, ground: &Ground, tall: &[(Vec2, f32, f32)]) -> Option<f32> {
    let terrain = &assets.world.terrain.hf;
    let courier = ground.at(COURIER.x, COURIER.y, 0.0);
    let stand = terrain.height(courier.x, courier.z);
    let level = (0..8).all(|step| {
        let at = Vec2::from_angle(step as f32 * std::f32::consts::FRAC_PI_4) * HULL.0;
        (terrain.height(courier.x + at.x, courier.z + at.y) - stand).abs() < HULL.1
    });
    if !level || stand < SHORE || !BELOW.contains(&(stand - ground.floor.y)) {
        return None;
    }
    let lens = ground.at(0.0, -camera::DISTANCE, camera::EYE);
    let (eye, hull) = (vec2(lens.x, lens.z), vec2(courier.x, courier.z));
    let ahead = Vec2::new(ground.at(0.0, 1.0, 0.0).x - ground.floor.x, ground.at(0.0, 1.0, 0.0).z - ground.floor.z);
    let blocked = tall.iter().any(|(at, wide, top)| {
        let away = *at - eye;
        let near = away.length() - wide < OPEN && away.dot(ahead) > (away.length() * SIDEWAYS.cos() - wide);
        near && *top > ground.floor.y - UNDER || at.distance(hull) < HULL.2 + wide
    });
    let clear = (1..12).all(|step| {
        let at = eye.lerp(hull, step as f32 / 12.0);
        terrain.height(at.x, at.y) < math::lerp(lens.y, stand + SEEN, step as f32 / 12.0)
    });
    if blocked || !clear {
        return None;
    }
    // how far trees and houses rise too high: beside the player above the heads, behind him above his hips
    let crowd = tall.iter().map(|(at, wide, top)| {
        let away = *at - eye;
        let aside = away.normalize_or_zero().angle_to(ahead).abs();
        let limit = if aside < BEHIND + wide / away.length() { HORIZON } else { HEADS };
        if aside < SIDEWAYS { (top - lens.y) / away.length() - limit } else { 0.0 }
    });
    let highest = crowd.fold(0.0, f32::max);
    let cost = (-2..=2).map(|ray| {
        let way = ahead.rotate(Vec2::from_angle(ray as f32 * SIDEWAYS * 0.45));
        let rise = |step: usize| {
            let far = 14.0 * 1.12f32.powi(step as i32);
            let at = eye + way * far;
            (terrain.height(at.x, at.y).max(0.0) - lens.y) / far
        };
        ((0..34).map(rise).fold(f32::MIN, f32::max) - HORIZON).abs()
    });
    Some(cost.sum::<f32>() + highest * CROWD)
}

/// Level place for the discs above `spot`.
fn lifted(assets: &Assets, spot: Vec3) -> Ground {
    let terrain = &assets.world.terrain.hf;
    let around = (0..24).map(|step| {
        let reach = AROUND * (1 + step % 3) as f32 / 3.0;
        let at = Vec2::from_angle(step as f32 * std::f32::consts::TAU / 24.0) * reach;
        terrain.height(spot.x + at.x, spot.z + at.y)
    });
    let highest = around.fold(spot.y, f32::max);
    Ground { floor: vec3(spot.x, highest + LIFT, spot.z), yaw: 0.0 }
}

/// Where the lobby stands in front of a backdrop. None: the first one, or one that is not there yet.
pub fn outlook(backdrop: u8) -> Option<Ground> {
    // without the new harbour town there is nothing to look at: the field in the light of that place instead
    if backdrop == HARBOUR && !pal_world::places::NEW_ON.contains(&"lantern") {
        return None;
    }
    let place = OUTLOOKS.get(usize::from(backdrop).checked_sub(1)?)?.as_ref()?;
    Some(before(place.eye, place.yaw))
}

/// The lobby for a lens at `eye` that looks in the direction `yaw`, degrees.
pub fn before(eye: Vec3, yaw: f32) -> Ground {
    let view = yaw.to_radians();
    let floor = eye - Vec3::Y * camera::EYE + math::yaw_dir(view) * camera::DISTANCE;
    Ground { floor, yaw: view - std::f32::consts::PI }
}

/// Neighbouring rotors turn against each other.
fn turn(index: usize) -> f32 {
    if index % 2 == 0 { 1.0 } else { -1.0 }
}

pub fn draw(assets: &Assets, ground: &Ground, backdrop: u8, time: f32, out: &mut FrameScene) {
    if outlook(backdrop).is_some() {
        return;
    }
    let Some(courier) = assets.ids.courier else { return };
    let at = ground.at(COURIER.x, COURIER.y, 0.0);
    let height = assets.world.terrain.hf.height(at.x, at.z) - assets.reg.asset(courier).min.y;
    let turned = Mat4::from_rotation_y(ground.yaw + COURIER_TURN);
    let place = Mat4::from_translation(vec3(at.x, height, at.z)) * turned;
    out.instances.push((courier, Instance::new(place)));
    let Some(rotor) = assets.ids.rotor else { return };
    for (index, hub) in pal_gear::COURIER_HUBS.iter().enumerate() {
        let spin = Mat4::from_rotation_y(ROTOR + index as f32 + turn(index) * time * IDLE);
        out.instances.push((rotor, Instance::new(place * pal_gear::props::rotor_mount(*hub) * spin)));
    }
}
