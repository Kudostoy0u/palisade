//! Region `lantern`: what stands and hangs at the blank side walls of Lanternmouth. Each wall has two or three things that tell who lives behind it, and no
//! two neighbours have the same set. The parts are in pal_props `region_lantern_walls.rs`; the houses are built by `r_lantern.rs`, which calls `walls` at the end.
use crate::plan::*;
use pal_core::*;

/// Half the thickness of a kit wall: what hangs starts on its face, not in its middle.
const FACE: f32 = 0.125;
const SEA: u32 = 0x3F7F78;
const OCHRE: u32 = 0xB98A4A;
const SLATE: u32 = 0x5C7488;
const CREAM: u32 = 0xDCCFAE;
const PLAIN: u32 = 0xFFFFFF;

/// One wall of 10 m.
pub struct Wall {
    /// middle of its foot: x, ground, z
    pub at: (f32, f32, f32),
    /// the way it looks
    pub yaw: f32,
    /// who lives behind it
    pub who: &'static str,
    /// mesh, place along the wall (-5..5, positive = left as you face it), height above the ground, tint
    pub has: &'static [(&'static str, f32, f32, u32)],
}

/// Heights: sills 1.15 and 5.15 m, the middle of a sign 5.55 m (between floor line and vents), a line of washing 5.0 m. Pipes run at +-4.2, between vent and wall anchor.
pub const WALLS: &[Wall] = &[
    // the way in from the east
    Wall { at: (642.5, 4., -15.), yaw: E, who: "boat goods", has: &[("wall_sign_boat", 0.3, 5.55, PLAIN), ("wall_leanto", 2.3, 0.0, PLAIN), ("wall_firewood", 2.2, 0.0, PLAIN), ("clutter/crate_wood", -1.3, 0.0, PLAIN), ("wall_pipe", -4.2, 0.0, PLAIN)] },
    Wall { at: (630., 4., -65.), yaw: E, who: "a family with children", has: &[("wall_win", -2.95, 5.15, OCHRE), ("wall_win", 2.95, 5.15, OCHRE), ("wall_wash", 0.0, 5.1, PLAIN), ("wall_firewood", 3.4, 0.0, PLAIN)] },
    Wall { at: (635., 4., -45.), yaw: N, who: "the ice hall", has: &[("wall_sign_fish", 0.0, 5.55, PLAIN), ("wall_win_shut", -2.5, 9.15, CREAM), ("wall_win_shut", 2.5, 9.15, CREAM), ("wall_baskets", -2.6, 0.0, PLAIN)] },
    Wall { at: (635., 4., -25.), yaw: S, who: "the ice hall's packers", has: &[("wall_win_shut", -2.5, 1.15, SEA), ("wall_nets", 1.6, 2.2, PLAIN)] },
    // the foot of the great stair, two pairs
    Wall { at: (550., 4., -100.), yaw: E, who: "the tea seller", has: &[("wall_sign_teapot", 0.2, 5.55, PLAIN), ("wall_win", 2.5, 1.15, SEA), ("wall_win", -1.6, 1.15, SEA), ("wall_pipe", -4.2, 0.0, PLAIN)] },
    Wall { at: (570., 4., -100.), yaw: W, who: "a large family", has: &[("wall_win", -2.95, 5.15, SLATE), ("wall_win", 2.95, 5.15, SLATE), ("wall_wash", 0.0, 5.1, PLAIN), ("wall_firewood", -2.4, 0.0, PLAIN)] },
    Wall { at: (550., 4., -115.), yaw: E, who: "the basket maker", has: &[("wall_leanto", -1.7, 0.0, PLAIN), ("wall_firewood", -1.8, 0.0, PLAIN), ("wall_baskets", 1.4, 0.0, PLAIN), ("wall_win_shut", 2.5, 5.15, SEA), ("wall_win_shut", -2.5, 5.15, SEA)] },
    Wall { at: (570., 4., -115.), yaw: W, who: "the lantern maker", has: &[("wall_sign_lantern", -0.2, 5.55, PLAIN), ("wall_win", -2.5, 1.15, CREAM), ("wall_win", 1.6, 1.15, CREAM), ("wall_pipe", 4.2, 0.0, PLAIN)] },
    // the west side, and the corner behind the east gate
    Wall { at: (495., 4., -15.), yaw: W, who: "the net loft", has: &[("wall_nets", 1.2, 2.2, PLAIN), ("wall_win_shut", -2.5, 5.15, SLATE), ("wall_win_shut", 2.5, 5.15, SLATE)] },
    Wall { at: (525., 4., -15.), yaw: E, who: "the sailmaker", has: &[("wall_wash_long", 0.0, 6.4, OCHRE), ("wall_win", -2.5, 9.15, SEA), ("wall_win", 2.5, 9.15, SEA), ("clutter/crate_wood", 2.9, 0.0, PLAIN), ("wall_baskets", 1.4, 0.0, PLAIN)] },
    Wall { at: (495., 4., -115.), yaw: W, who: "the charcoal burner", has: &[("wall_leanto", 1.4, 0.0, PLAIN), ("wall_firewood", 1.3, 0.0, PLAIN), ("wall_win_shut", -2.5, 5.15, OCHRE), ("wall_pipe", 4.2, 0.0, PLAIN)] },
    Wall { at: (620., 4., -115.), yaw: E, who: "two sisters", has: &[("wall_win", -2.5, 5.15, SEA), ("wall_win", 2.5, 5.15, SEA), ("wall_firewood", -1.4, 0.0, PLAIN)] },
    // up the hill
    Wall { at: (545., 12., -140.), yaw: E, who: "a family", has: &[("wall_win", -2.95, 5.15, SLATE), ("wall_win", 2.95, 5.15, SLATE), ("wall_wash", 0.0, 5.1, PLAIN), ("wall_baskets", 2.2, 0.0, PLAIN)] },
    Wall { at: (570., 12., -140.), yaw: W, who: "the carpenter", has: &[("wall_leanto", -1.5, 0.0, PLAIN), ("wall_firewood", -1.7, 0.0, PLAIN), ("wall_win_shut", 2.5, 5.15, OCHRE), ("wall_pipe", 4.2, 0.0, PLAIN)] },
    Wall { at: (510., 17., -170.), yaw: W, who: "the tea sheds", has: &[("wall_sign_teapot", 0.0, 5.55, PLAIN), ("wall_baskets", -2.2, 0.0, PLAIN)] },
    Wall { at: (605., 17., -170.), yaw: E, who: "the dyer", has: &[("wall_wash_long", 0.0, 6.4, SLATE), ("wall_win_shut", 2.5, 1.15, SLATE), ("wall_baskets", -2.0, 0.0, PLAIN)] },
];

/// The paving at the foot of the houses lies this much below their floor.
const PAVING: f32 = 0.065;

pub fn walls(p: &mut Plan) {
    for w in WALLS {
        let q = Quat::from_rotation_y(w.yaw);
        for &(mesh, along, up, tint) in w.has {
            // what is not made for a wall stands with its back a hand's breadth from it
            let out = match mesh { "clutter/crate_wood" => 0.75, _ => FACE };
            let up = if up == 0.0 { -PAVING } else { up };
            let c = vec3(w.at.0, w.at.1, w.at.2) + q * vec3(along, up, -out);
            let mesh = if mesh.contains('/') { mesh.to_string() } else { format!("lantern/{mesh}") };
            p.props.push(Prop { mesh, p: vec2(c.x, c.z), y: Y::Abs(c.y), yaw: w.yaw, scale: 1.0, tint: mesh::rgb(tint), r: 0.01 });
        }
    }
}
