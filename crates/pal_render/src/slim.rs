//! Slender upright things (lamp posts, masts, signs) between the lens and the watched body leave the picture as a whole or stay as a whole.
//! The rule for everything wider works per pixel (`lens_view` in mesh.metal). Out of a post it cut only the middle: a stump and a floating top were left.
use crate::assets::CullObj;
use pal_core::glam::*;

/// Bit in a list entry: `keep` decides about this thing, the rule per pixel does not touch it. The shader sees it as bit 8 of the fade code.
pub const WHOLE: u32 = 1 << 30;
/// Half the greatest width of a slender thing, metres. A lamp post with its arm fits, a tree's crown does not.
const SLIM_HALF: f32 = 0.9;
/// Half width times half depth, square metres: keeps out boxes and pillars, which hide more than a line.
const SLIM_AREA: f32 = 0.4;
/// Metres from the middle line of a post to its surface.
const STEM: f32 = 0.12;
/// Width of the way at the lens, metres. Mirror of the 0.15 in `lens_view`.
const LENS_R: f32 = 0.15;
/// The way ends this far in front of the body, metres: what stands beside the body stays. Mirror of `lens_view`.
const BODY: f32 = 0.5;
/// Shares of the way's half width: nearer than `GO` to its middle a post goes, farther than `BACK` it comes back. The gap keeps it from flickering.
const GO: f32 = 0.50;
const BACK: f32 = 0.70;
/// Seconds in which a post goes or comes.
const FADE_TIME: f32 = 0.15;
/// Below this share nothing is drawn: single dots in the sky look like dirt.
const LAST: f32 = 0.1;
/// Places along the way at which the distance is taken.
const STEPS: u32 = 32;

pub fn is_slim(o: &CullObj) -> bool {
    let wide = o.half.x.max(o.half.z);
    wide < SLIM_HALF && o.half.x * o.half.z < SLIM_AREA && o.half.y > 1.2 * wide
}

/// How near the way from the lens to the body passes to the post, as a share of the way's half width there. 0 = through it.
/// `way` = lens, body, half width at the body. The post is a line at `o.stem` over the height of the thing's box.
fn nearness(way: (Vec3, Vec3, f32), o: &CullObj) -> f32 {
    let (from, to, open) = way;
    let end = 1.0 - BODY / from.distance(to).max(BODY);
    let at = |i: u32| {
        let k = end * i as f32 / STEPS as f32;
        let p = from.lerp(to, k);
        let up = ((p.y - o.c.y).abs() - o.half.y).max(0.0);
        let side = (p.xz().distance(o.stem) - STEM).max(0.0);
        side.hypot(up) / (LENS_R + (open - LENS_R) * k)
    };
    (0..=STEPS).map(at).fold(f32::MAX, f32::min)
}

#[derive(Clone, Copy)]
struct Held { thing: u32, keep: f32, gone: bool }
/// The slender things that touch the way now, from frame to frame.
#[derive(Default)]
pub struct Slim { held: Vec<Held>, next: Vec<Held> }
impl Slim {
    /// Still on its way out or back, whether it touches the way or not.
    #[inline] pub fn holds(&self, thing: u32) -> bool { self.held.iter().any(|h| h.thing == thing) }
    /// Share of the thing to draw, 0 to 1. `dt` in seconds; 0 (a frozen picture, a cut) goes to the end at once.
    pub fn keep(&mut self, thing: u32, o: &CullObj, way: Option<(Vec3, Vec3, f32)>, dt: f32) -> f32 {
        let was = self.held.iter().find(|h| h.thing == thing).copied().unwrap_or(Held { thing, keep: 1.0, gone: false });
        let near = way.map_or(f32::MAX, |w| nearness(w, o));
        let gone = near < if was.gone { BACK } else { GO };
        let step = if dt > 0.0 { dt / FADE_TIME } else { 1.0 };
        let keep = if gone { (was.keep - step).max(0.0) } else { (was.keep + step).min(1.0) };
        if gone || keep < 1.0 { self.next.push(Held { thing, keep, gone }) }
        if keep < LAST { 0.0 } else { keep }
    }
    pub fn end_frame(&mut self) { std::mem::swap(&mut self.held, &mut self.next); self.next.clear() }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A post 6 m high with an arm of 0.7 m, its foot at `x`, `z`.
    fn post(x: f32, z: f32) -> CullObj {
        CullObj { c: vec3(x + 0.3, 3.0, z), half: vec3(0.45, 3.0, 0.15), stem: vec2(x, z), r: 3.1, mesh: 0, inv_scale: 1.0 }
    }
    const WAY: Option<(Vec3, Vec3, f32)> = Some((Vec3::new(0.0, 2.0, 4.0), Vec3::new(0.0, 1.5, 0.0), 1.0));
    fn run(s: &mut Slim, o: &CullObj, frames: u32) -> f32 {
        let mut k = 1.0;
        for _ in 0..frames { k = s.keep(7, o, WAY, 1.0 / 60.0); s.end_frame() }
        k
    }
    #[test] fn a_post_in_front_of_the_body_goes_whole() {
        assert!(is_slim(&post(0.0, 2.0))); assert_eq!(run(&mut Slim::default(), &post(0.1, 2.0), 20), 0.0)
    }
    #[test] fn a_post_at_the_edge_stays_whole() { assert_eq!(run(&mut Slim::default(), &post(0.95, 2.0), 20), 1.0) }
    #[test] fn a_post_beside_the_body_stays() { assert_eq!(run(&mut Slim::default(), &post(0.8, -0.4), 20), 1.0) }
    #[test] fn between_the_two_limits_it_stays_as_it_was() {
        let x = (0..200).map(|i| i as f32 * 0.01).find(|&x| nearness(WAY.unwrap(), &post(x, 2.0)) > 0.6).unwrap();
        let mut s = Slim::default(); assert_eq!(run(&mut s, &post(x, 2.0), 20), 1.0);
        run(&mut s, &post(0.0, 2.0), 20); assert_eq!(run(&mut s, &post(x, 2.0), 20), 0.0); assert!(s.holds(7));
        assert_eq!(run(&mut s, &post(3.0, 2.0), 20), 1.0); assert!(!s.holds(7));
    }
    #[test] fn no_last_single_dots() {
        let (mut s, o) = (Slim::default(), post(0.0, 2.0));
        for _ in 0..20 { let k = s.keep(7, &o, WAY, 1.0 / 90.0); s.end_frame(); assert!(k == 0.0 || k >= LAST, "{k}") }
    }
    #[test] fn a_frozen_picture_shows_the_end() { assert_eq!(Slim::default().keep(7, &post(0.0, 2.0), WAY, 0.0), 0.0) }
    #[test] fn houses_and_crowns_are_not_slender() {
        for half in [vec3(3.0, 5.0, 3.0), vec3(2.5, 2.0, 0.1), vec3(0.7, 3.0, 0.7)] { assert!(!is_slim(&CullObj { half, ..post(0.0, 0.0) })) }
    }
}
