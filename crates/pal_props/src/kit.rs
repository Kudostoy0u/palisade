//! Modular building kit: `kit/{style}/{part}` for six styles. Start with [`assembly_notes`] when placing pieces.
use pal_core::*;
use rayon::prelude::*;
#[path = "kit_break.rs"]
pub mod breakage;
#[path = "kit_dress.rs"]
pub mod dress;
#[path = "kit_example.rs"]
pub mod example;
#[path = "kit_extra.rs"]
pub mod extra;
#[path = "kit_geo.rs"]
pub mod geo;
#[path = "kit_closed.rs"]
pub mod closed;
#[path = "kit_lining.rs"]
pub mod lining;
#[path = "kit_misc.rs"]
pub mod misc;
#[path = "kit_roof.rs"]
pub mod roof;
#[path = "kit_room.rs"]
pub mod room;
#[path = "kit_shophouse.rs"]
pub mod shophouse;
#[path = "kit_kiln.rs"]
pub mod kiln;
#[path = "kit_ruin.rs"]
pub mod ruin;
#[path = "kit_thatch.rs"]
pub mod thatch;
#[path = "kit_style.rs"]
pub mod style;
#[path = "kit_wall.rs"]
pub mod wall;
pub use breakage::{debris, Chunk};
pub use dress::dress;
pub use example::{example, Example};
pub use lining::{hangs, lining, Hang};
use style::St;
use wall::{DOOR, H, HI, T, TI, WIDE};

/// Every part name, valid for every style.
pub const PARTS: [&str; 27] = ["wall", "wall_window", "wall_window2", "wall_door", "wall_wide", "wall_half", "gable_l", "gable_r", "inner_wall", "inner_door", "corner", "floor", "foundation", "roof_flat", "parapet", "roof_slope", "roof_ridge", "stairs", "floor_stairwell", "porch", "chimney", "awning", "door_panel", "sign_blank", "wall_stub", "wall_low", "parapet_corner"];

/// Add-ons (round 2), valid for every style. Same frames as the part they attach to: see [`assembly_notes`].
pub const EXTRAS: [&str; 22] = ["corner_l", "corner_re", "pilaster", "wall_bay", "dormer", "leanto", "balcony", "landing", "stairs_ext", "downpipe", "downpipe_top", "downpipe_foot", "downpipe_one", "downpipe_hopper", "downpipe_hopper_one", "hood", "awning_small", "vent_wall", "cooler", "vent_roof", "aerial", "ceiling_light"];
/// Build one LOD (0..=2) of a part. None for unknown names.
pub fn part_mesh(st: St, part: &str, lod: u8) -> Option<MeshData> {
    let w = |ops: &[wall::Op]| wall::wall(st, lod, -2.5, 2.5, ops, None);
    Some(match part {
        "wall" => w(&[]), "wall_window" => w(&wall::window(st)), "wall_window2" => w(&wall::window2(st)), "wall_door" => w(&[DOOR]), "wall_wide" => w(&[WIDE]), "wall_half" => wall::wall(st, lod, 0.0, 2.5, &[], None), "wall_stub" => wall::wall(st, lod, -2.5, 0.0, &[], None),
        "wall_low" => wall::low(st, lod), "gable_l" => wall::wall(st, lod, -2.5, 2.5, &[], Some(1.0)), "gable_r" => wall::wall(st, lod, -2.5, 2.5, &[], Some(-1.0)), "inner_wall" => wall::partition(st, lod, false), "inner_door" => wall::partition(st, lod, true), "corner" => wall::corner(st, lod),
        "floor" => roof::floor(st, lod, false), "floor_stairwell" => roof::floor(st, lod, true), "foundation" => roof::foundation(st, lod), "roof_flat" => roof::roof_flat(st, lod), "parapet" => wall::parapet(st, lod), "parapet_corner" => wall::parapet_corner(st, lod), "roof_slope" => roof::roof_slope(st, lod), "roof_ridge" => roof::roof_ridge(st, lod),
        "stairs" => misc::stairs(st, lod), "porch" => misc::porch(st, lod), "chimney" => misc::chimney(st, lod), "awning" => misc::awning(st, lod), "door_panel" => misc::door_panel(st, lod), "sign_blank" => misc::sign(st, lod),
        "corner_l" => wall::post(st, lod, wall::Post::Ell), "pilaster" => wall::post(st, lod, wall::Post::Half), "corner_re" => wall::corner_re(st, lod), "wall_bay" => extra::bay(st, lod), "dormer" => extra::dormer(st, lod), "leanto" => extra::leanto(st, lod), "balcony" => extra::balcony(st, lod, false), "landing" => extra::balcony(st, lod, true), "stairs_ext" => extra::stairs_ext(st, lod),
        "downpipe" => extra::downpipe(st, lod, 0, false), "downpipe_top" => extra::downpipe(st, lod, 1, false), "downpipe_foot" => extra::downpipe(st, lod, 0, true), "downpipe_one" => extra::downpipe(st, lod, 1, true), "downpipe_hopper" => extra::downpipe(st, lod, 2, false), "downpipe_hopper_one" => extra::downpipe(st, lod, 2, true),
        "hood" => extra::canopy(st, lod, false), "awning_small" => extra::canopy(st, lod, true), "vent_wall" => extra::vent_wall(st, lod), "cooler" => extra::cooler(st, lod), "vent_roof" => extra::vent_roof(st, lod), "aerial" => extra::aerial(st, lod), "ceiling_light" => extra::ceiling_light(st, lod), _ => return None,
    })
}
/// Colliders of a part.
pub fn part_shapes(st: St, part: &str) -> Vec<Shape> {
    let w = |ops: &[wall::Op]| wall::wall_shapes(-2.5, 2.5, H, T, ops); let b = |c: Vec3, s: Vec3| vec![Shape::boxy(c, s)];
    match part {
        "wall" => w(&[]), "wall_window" => w(&wall::window(st)), "wall_window2" => w(&wall::window2(st)), "wall_door" => w(&[DOOR]), "wall_wide" => w(&[WIDE]), "wall_half" => wall::wall_shapes(0.0, 2.5, H, T, &[]), "wall_stub" => wall::wall_shapes(-2.5, 0.0, H, T, &[]), "wall_low" => wall::wall_shapes(-2.5, 2.5, 2.5, T, &[]),
        "gable_l" => wall::gable_shapes(1.0), "gable_r" => wall::gable_shapes(-1.0), "inner_wall" => wall::wall_shapes(-2.5, 2.5, HI, TI, &[]), "inner_door" => wall::wall_shapes(-2.5, 2.5, HI, TI, &[DOOR]), "corner" => b(vec3(0.0, 2.0, 0.0), vec3(0.35, 4.0, 0.35)),
        "floor" => roof::floor_shapes(false), "floor_stairwell" => roof::floor_shapes(true), "foundation" => b(vec3(0.0, -0.75, 0.0), vec3(5.0, 1.5, 5.0)), "roof_flat" => b(vec3(0.0, 0.125, 0.0), vec3(5.0, 0.25, 5.0)), "parapet_corner" => { let c = T + wall::cornice(st) + 0.02; vec![Shape::boxy(vec3(0.0, 0.3, 0.0), vec3(0.35, 0.6, 0.35)), Shape::boxy(vec3(0.0, 0.79, 0.0), vec3(c * 2.0, 0.46, c * 2.0))] }, "parapet" => { let d = wall::cornice(st); vec![Shape::boxy(vec3(0.0, 0.45, 0.0), vec3(5.0, 0.9, T * 2.0)), Shape::boxy(vec3(0.0, 0.74, -T - d * 0.5), vec3(5.0, 0.32, d))] }, "roof_slope" => roof::roof_slope_shapes(), "roof_ridge" => roof::roof_ridge_shapes(),
        "stairs" => misc::stairs_shapes(), "porch" => misc::porch_shapes(st), "chimney" => misc::chimney_shapes(st), "awning" => misc::awning_shapes(), "door_panel" => misc::door_shapes(), "sign_blank" => b(vec3(0.0, 0.0, -0.045), vec3(3.0, 0.8, 0.09)), 
        "corner_l" => vec![Shape::boxy(vec3(0.0, 2.0, -0.0975), vec3(0.35, 4.0, 0.155)), Shape::boxy(vec3(-0.0975, 2.0, 0.0775), vec3(0.155, 4.0, 0.195))], "pilaster" => b(vec3(0.0, 2.0, -0.0975), vec3(0.35, 4.0, 0.155)), "corner_re" => b(vec3(T * 0.5, 1.87, T * 0.5), vec3(T, 3.74, T)),
        "wall_bay" => extra::bay_shapes(st), "dormer" => extra::dormer_shapes(), "leanto" => extra::leanto_shapes(), "balcony" => extra::balcony_shapes(false), "landing" => extra::balcony_shapes(true), "stairs_ext" => extra::stairs_ext_shapes(), "hood" => extra::canopy_shapes(st, false), "awning_small" => extra::canopy_shapes(st, true),
        "cooler" => b(vec3(-1.3, 2.74, -T - 0.235), vec3(0.88, 0.6, 0.37)), "vent_roof" => vec![Shape::Cyl { c: vec3(0.0, 0.0, 0.0), r: 0.26, h: 0.82 }], "aerial" => vec![Shape::Cyl { c: Vec3::ZERO, r: 0.05, h: 1.5 }],
        _ => vec![], // pipes, vents and lamps never snag a body or stop a shot
    }
}
/// Mesh name of a part in a finish (0..[`style::FINISHES`]). Parts that do not change colour keep their plain name, so this is safe for every part.
pub fn part_name(style: &str, part: &str, finish: u8) -> String { let f = style::pick(style == "cabin", finish); if f == 0 || !repaints(style, part) { format!("kit/{style}/{part}") } else { format!("kit/{style}/{part}.{}", [' ', 'b', 'c', 'd', 'e'][f as usize]) } }
/// Wall panels that can stand on the foundation.
pub const GROUND: [&str; 8] = ["wall", "wall_window", "wall_window2", "wall_door", "wall_wide", "wall_half", "wall_stub", "wall_bay"];
/// Same as [`part_name`]: every wall panel carries the dirt at its foot itself, a separate ground-storey mesh cost too many draw calls.
pub fn ground_name(style: &str, part: &str, finish: u8) -> String { part_name(style, part, finish) }
/// `wall_door.c` -> `wall_door`: use before looking a part up by name.
pub fn base_part(part: &str) -> &str { part.split('.').next().unwrap_or(part) }
/// Does this part change colour between finishes? If not, only the plain mesh exists.
pub fn repaints(style: &str, part: &str) -> bool {
    let trim = matches!(style, "modern" | "industrial" | "cabin"); // styles whose trim colour is part of the finish
    match part { "awning" | "awning_small" => false, "foundation" | "sign_blank" | "aerial" | "ceiling_light" | "cooler" | "vent_roof" => false, "floor" => style == "brick", "stairs" | "floor_stairwell" => matches!(style, "brick" | "modern" | "cabin"), "roof_flat" => trim || style == "brick", "chimney" => style == "barn", "inner_wall" | "inner_door" => matches!(style, "suburb" | "brick" | "modern"),
        "corner" | "corner_l" | "pilaster" | "parapet_corner" => trim || style == "brick", "corner_re" => matches!(style, "brick" | "modern" | "industrial"), "balcony" | "landing" => matches!(style, "suburb" | "brick" | "modern" | "cabin"), "stairs_ext" => matches!(style, "brick" | "modern" | "cabin"), "vent_wall" => matches!(style, "cabin" | "brick"), "hood" => style != "industrial", "roof_ridge" | "door_panel" => style != "modern", p if p.starts_with("downpipe") => style == "brick", _ => true }
}
/// Look of one building. Tints only add a little age on top of the finish.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scheme { pub finish: u8, pub wall: [u8; 4], pub roof: [u8; 4] }
/// Scheme for house number `n` of a street: `n` and `n + 1` never share a finish. Use n + 2 across the road.
pub fn scheme(seed: u32, n: u32) -> Scheme {
    const AGE: [[u8; 4]; 4] = [[255, 255, 255, 255], [246, 244, 240, 255], [255, 249, 238, 255], [238, 240, 240, 255]]; const ROOF: [[u8; 4]; 3] = [[255, 255, 255, 255], [240, 236, 232, 255], [226, 230, 236, 255]];
    let step = if seed & 1 == 0 { 1 } else { 3 }; let h = (pal_core::math::hash2(n as i32, seed as i32, 17) * 65536.0) as usize; Scheme { finish: ((seed >> 1).wrapping_add(n.wrapping_mul(step)) % style::FINISHES as u32) as u8, wall: AGE[h % 4], roof: ROOF[h / 4 % 3] }
}
pub fn register(reg: &mut MeshRegistry) {
    let jobs: Vec<(St, &str, &str)> = style::STYLES.iter().flat_map(|(s, n)| PARTS.iter().chain(&EXTRAS).chain(&breakage::CHUNKS).map(move |p| (*s, *n, *p))).collect();
    let built: Vec<_> = jobs.par_iter().map(|&(s, n, p)| {
        let debris = p.starts_with("chunk"); let l: Vec<MeshData> = if debris { vec![breakage::chunk(s, p)] } else { (0..3).filter_map(|l| part_mesh(s, p, l)).collect() }; let r = l.first().map_or(1.0, |m| { let (a, b) = m.bounds(); (b - a).length() * 0.5 }); let d = if debris { [70.0; 3] } else if r > 2.0 { [32.0, 95.0, 1600.0] } else { [18.0, 60.0, 500.0] }; let sh = part_shapes(s, p);
        (0..style::FINISHES).chain((n == "cabin").then_some(style::RIVER)).filter(|f| *f == 0 || repaints(n, p)).map(|f| { let v = l.iter().zip(d).enumerate().map(|(lod, (m, d))| { let mut m = if f == 0 { m.clone() } else { style::repaint(m, s, f).unwrap_or_else(|| m.clone()) }; style::strip_roles(&mut m); if let Some(h) = dress::hung(s, p, f, lod as u8) { m.append(&h); } (m, d) }).collect::<Vec<_>>(); (part_name(n, p, f), v, sh.clone()) }).collect::<Vec<_>>() }).collect();
    for (name, l, sh) in built.into_iter().flatten() { reg.add_lods(&name, l, sh); }
    dress::register(reg);
    closed::register(reg);
    shophouse::register(reg);
    kiln::register(reg);
    thatch::register(reg);
    ruin::register(reg);
    room::register(reg);
    misc::register_inner_doors(reg);
    extra::register_roof_units(reg);
    let jobs: Vec<(St, &str, &str, &str)> = style::STYLES.iter().filter(|s| lining::LINED.contains(&s.1)).flat_map(|(s, n)| lining::LINED_PARTS.iter().flat_map(move |p| lining::ROOMS.iter().map(move |r| (*s, *n, *p, *r)))).collect();
    let built: Vec<_> = jobs.par_iter().map(|&(s, n, p, r)| { let l: Vec<(MeshData, f32)> = [(0u8, 20.0), (1, 42.0)].into_iter().filter_map(|(k, d)| lining::mesh(s, k, p, r).map(|mut m| { style::strip_roles(&mut m); (m, d) })).collect(); (format!("kit/{n}/lining_{r}_{p}"), l) }).collect();
    for (name, l) in built { if !l.is_empty() { reg.add_lods(&name, l, vec![]); } }
}

/// Yaw (radians) that points a wall's exterior along a world direction: 'N' = -Z, 'E' = +X, 'S' = +Z, 'W' = -X.
pub fn yaw_facing(dir: char) -> f32 { use std::f32::consts::*; match dir { 'E' => -FRAC_PI_2, 'S' => PI, 'W' => FRAC_PI_2, _ => 0.0 } }
/// Which gable to use for a half-span whose exterior faces `yaw` when the ridge lies toward world direction `to_ridge` (x, z).
pub fn gable_for(yaw: f32, to_ridge: Vec2) -> &'static str { let x = Quat::from_rotation_y(yaw) * Vec3::X; if x.x * to_ridge.x + x.z * to_ridge.y > 0.0 { "gable_l" } else { "gable_r" } }
/// Wall colours per style for `WorldObject.tint` (sRGB multiplier over the primary paint). Neighbouring houses should not repeat.
pub fn tints(style: &str) -> &'static [[u8; 4]] { match style {
    "suburb" => &[[255, 244, 218, 255], [146, 188, 216, 255], [255, 198, 160, 255], [188, 224, 194, 255]], "brick" => &[[255, 255, 255, 255], [240, 226, 214, 255], [255, 236, 214, 255]], "barn" => &[[255, 255, 255, 255], [240, 226, 220, 255]],
    "modern" => &[[255, 255, 255, 255], [236, 232, 226, 255]], "industrial" => &[[255, 255, 255, 255], [255, 226, 196, 255]], _ => &[[255, 255, 255, 255], [240, 226, 210, 255], [226, 214, 206, 255]] } }

/// # Assembly notes for the world layout
///
/// Storey n has its floor at `y0 + 4n`. Yaw 0 faces -Z (north); see [`yaw_facing`].
///
/// **Walls** sit on cell edges (centre of the edge, at floor level). North edge yaw 0, west +90 deg, south 180, east -90. Local +X runs to a visitor's LEFT.
/// Put a `corner` at every outside and inside corner of every storey: walls only meet at their centre lines, the post fills the notch. It is symmetric.
/// `wall_half` covers local x 0..2.5 and `wall_stub` (extra) x -2.5..0, so both together fill one edge.
///
/// **Floors**: `foundation` and `floor` go at the same position and height (ground floor); upper floors at `y0 + 4n`. The top storey needs `floor` or
/// `roof_flat` at `y0 + 4 * storeys` for a ceiling, otherwise the rooms are open to the roof space (right for barns, sheds and cabins).
///
/// **Gabled roof, ridge along world X, building 10 m deep** (cells centred at z = -2.5 and +2.5, wall tops at Y):
/// * `roof_slope` at (cell x, Y, -2.5) yaw 0 and (cell x, Y, +2.5) yaw 180. The low eave is at local -Z.
/// * `roof_ridge` at (cell x, Y + 2.5, 0) yaw 0, one per cell of length.
/// * West end (exterior yaw +90): `gable_r` at z = -2.5, `gable_l` at z = +2.5. East end (yaw -90): `gable_l` at z = -2.5, `gable_r` at z = +2.5.
///   All at height Y on the wall line. [`gable_for`] works this out for any orientation.
/// * For a ridge along Z rotate the whole arrangement by 90 deg. Slopes overhang the eaves by 0.5 m and the verges by 0.4 m; the overhang hides inside a
///   neighbouring slope, so slopes tile along the ridge. Only a 10 m deep span closes. A single slope works as a lean-to: use `wall_low` (extra, 2.5 m) at the tall edge.
///
/// **Flat roof**: `roof_flat` at Y on every cell, `parapet` at Y on the outer edges with the same yaw as the wall below, and `parapet_corner` (extra) at Y on every outside corner.
///
/// **Stairs**: `stairs` at the cell centre on the lower floor climbs toward local -Z; put `floor_stairwell` on the storey above with the SAME position and yaw.
/// You arrive at local -Z, so the neighbouring cell on that side must have a floor and no wall between.
///
/// **Attachments** share the wall's position and yaw: `porch` (deck at y = 0, three steps reach 0.95 m past the deck and 0.6 m down), `awning` (over `wall_wide` / `wall_window2`).
/// `door_panel`: the hinge edge is local x = 0, so closed = wall transform * (-0.63, 0, 0); swing by adding yaw. `sign_blank`: centred, back at z = 0: wall transform * (0, 3.36, -0.2) on brick.
/// `chimney`: origin where the stack meets the roof surface: `eave height + 0.5 * distance from the wall line + 0.268` on a slope, `Y + 0.25` on `roof_flat`.
/// Its base is flat and sunk 0.16-0.24 m, so on a slope about 0.1 m of it shows under the uphill side: give rooms below a ceiling (`floor` at Y) or accept a flue collar.
///
/// **Tint** recolours cladding, roof covering, awning cloth, door leaf and sign face only. Trim, glass, interiors, floors and foundations ignore it. Tint roofs separately from walls. See [`tints`].
///
/// ## Finishes and add-ons (round 2)
/// The quickest start is [`example()`]: three complete buildings per style with parts, doors, lamp positions and walkable stair paths, all driven by the
/// character controller in the kit check.
///
/// **Finish**: take one [`scheme`] per building (`n` = house number, `n + 2` across the road) and name every part with [`part_name`]. A finish changes walls,
/// frames, shutters, door, room colours and roof together; `Scheme.wall` / `.roof` are light age tints on top. Look names up through [`base_part`].
///
/// **Corners**: `corner_l` replaces `corner` at outside corners and stays out of the room. Yaw 0 fits the north-west corner; north-east is
/// `yaw_facing('E')`, south-east `'S'`, south-west `'W'`. `pilaster` goes where two panels meet in a straight wall, with the wall's yaw.
/// `corner_re` closes the room side of a corner that turns INTO the house (yaw 0: the walls run off toward -X and -Z).
///
/// **With the position and yaw of a wall**: `wall_bay` (replaces the panel, stands out 0.82 m), `hood` (over `wall_door`), `awning_small` (over `wall_window`), `balcony` (needs a
/// `wall_door` on an upper storey), `vent_wall` and `cooler` (blank wall or the free half of a window panel), `leanto` (blank ground-floor wall, 3.5 x 1.55 m, closed).
/// `stairs_ext` on a blank ground-floor panel climbs from its local +X end to its -X end; `landing` goes one storey up on the next panel toward local -X, over a `wall_door`.
///
/// **Rain pipes** stand at local x = -2.24. One storey: `downpipe_one`; several: `downpipe_foot`, `downpipe`..., `downpipe_top`. They meet the gutters of `roof_slope` in suburb, brick
/// and industrial. Under a parapet use `downpipe_hopper` / `downpipe_hopper_one`. Blank industrial walls already carry a pipe.
///
/// **Roof**: `dormer` has the position and yaw of the `roof_slope` it sits on. `aerial`: ridge height + 0.32, or `Y + 0.25` on a flat roof. `vent_roof`: `Y + 0.25`.
/// A lower gable that runs against a taller wall must be moved 0.28 m away from it, or its verge pokes into the room.
///
/// **Lamps**: `ceiling_light` hangs from the ceiling underside (floor + 3.75, or + 3.98 below `roof_flat`); the mesh only glows, so add a PointLight 0.6 m lower.
///
/// **Parapets** now carry a cornice 0.16 to 0.34 m deep; `parapet_corner` is as deep, so keep it at every free corner.
///
/// **Windows**: [`dress()`] names what stands in or in front of a window (`curtain`, `blind`, `plant`, `lit`, `boarded`); same position and yaw as the panel, tint from
/// [`dress::CLOTH`], choice from [`dress::pick`]. All are `solid: false` except `boarded`, which has colliders. Remove them with their panel.
///
/// **Room finishes**: [`lining()`] names a thin wall finish by room type (`bed`, `study`, `kitchen`, `hall`, `store`) for suburb, brick and modern panels; place it with the
/// panel's position and yaw (on the far face of `inner_wall` / `inner_door` add PI), `solid: false`, no harvest, tint from [`lining::tints`]. It must be removed with its panel.
/// [`hangs`] lists the free rectangles of a panel for pictures and shelves, on top of the lining.
///
/// **Destruction**: [`debris`] lists the chunks of a part in its own frame, for `pal_fx`'s shatter.
pub fn assembly_notes() -> &'static str { "see the rustdoc of pal_props::kit::assembly_notes" }
