//! Building on the HUD: strength bars and the reason a piece was refused. pal_build decides both, pal_ui draws them.
use pal_core::{scene::Camera, *};
use pal_sim::{Actor, Sim};

/// Recently hit pieces further away than this show no bar.
const RANGE: f32 = 60.0;

pub fn hud(sim: &Sim, a: &Actor, cam: &Camera, h: &mut HudState) {
    h.strengths.clear(); h.build_refusal = None; if !a.alive { return }
    h.strengths = sim.build.strengths(cam.pos, cam.fwd(), a.mv.eye(), RANGE, &sim.phys);
    // Any material will do: the simulation takes the next one when the chosen one has run out. A refused press outside build mode has other reasons.
    if let (Some(_), Some(p)) = (a.build_piece, &a.placement) { h.build_refusal = sim.build.refusal(p, a.res.iter().any(|r| *r >= pal_build::PIECE_COST), &sim.phys) }
}
