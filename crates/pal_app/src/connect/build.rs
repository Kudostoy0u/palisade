//! Building on the HUD: strength bars and the reason a piece was refused. pal_build decides both, pal_ui draws them.
use crate::{autorun::Args, cheats, play::Match};
use pal_core::{scene::Camera, *};
use pal_sim::{Actor, Sim};

/// Recently hit pieces further away than this show no bar.
const RANGE: f32 = 60.0;

pub fn hud(sim: &Sim, a: &Actor, cam: &Camera, h: &mut HudState) {
    h.strengths.clear(); h.build_refusal = None; h.build_cost = None; h.build_hold = false; if !a.alive { return }
    h.strengths = sim.build.strengths(cam.pos, cam.fwd(), a.mv.eye(), RANGE, &sim.phys);
    // Any material will do: the simulation takes the next one when the chosen one has run out. A refused press outside build mode has other reasons.
    if let (Some(_), Some(p)) = (a.build_piece, &a.placement) { h.build_refusal = sim.build.refusal(p, a.res.iter().any(|r| *r >= pal_build::PIECE_COST), &sim.phys);
        // 9: the price does not depend on what one can pay
        h.build_hold = a.input.fire; h.build_cost = Some((pal_build::PIECE_COST, if sim.build.cover_above(p, a.mv.pos, 9).is_some() { pal_build::PIECE_COST } else { 0 })) }
}
/// `piece [DIST]`: stand before the nearest built piece, on the side one is on, and look at its middle.
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> {
    let me = m.me().mv.pos; let b = &m.sim.build; let mut ids: Vec<u32> = b.pieces.keys().copied().collect(); ids.sort_unstable();
    let c = ids.into_iter().filter_map(|i| b.bounds(i)).map(|x| x.0).min_by(|x, y| x.distance_squared(me).total_cmp(&y.distance_squared(me))).ok_or("nothing is built")?;
    let side = ((me - c) * vec3(1.0, 0.0, 1.0)).normalize_or(Vec3::Z); let q = c + side * a.opt(1, 1.6)?; let y = m.sim.phys.ground(q.x, q.z); cheats::put(m, 0, vec3(q.x, y, q.z)); cheats::aim_at(m, vec3(c.x, y + 1.3, c.z)); Ok(())
}
