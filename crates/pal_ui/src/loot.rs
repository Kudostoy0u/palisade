//! The mark that leads a newcomer to his first weapon: on the closed locker while it is near, otherwise an arrow
//! towards it. When it shows and which locker it means is decided by the lessons (`pal_app`, `guide.rs`).

use crate::rose::{bearing, heading, on_dial};
use crate::{draw::*, icons::Icon, *};
use pal_core::options::LootMark;

/// Above the floor of the locker, metres.
const OVER: f32 = 1.5;
/// Radius of the disc, design units: the same size at every distance, so that it can be read at 80 m.
const DISC: f32 = 19.0;
/// Half the width and height of the ring that carries the mark when the locker is outside the picture. It lies
/// outside the ring of the mates.
const RING: Vec2 = vec2(392.0, 272.0);
/// The mark keeps this far from the edge of the picture.
const EDGE: f32 = 60.0;
/// It gives way to the crosshair within this distance, and nearer than this many metres the locker speaks for itself.
const AIM: f32 = 80.0;
const HERE: f32 = 4.0;

impl Ui {
    pub(crate) fn loot_mark(&mut self, cx: &mut Cx) {
        let h = cx.h;
        let Some(mark) = h.loot.filter(|m| m.pos.is_finite() && m.metres.is_finite()) else { return };
        if mark.near && mark.metres < HERE {
            return;
        }
        let middle = vec2(cx.w, cx.hh) * 0.5;
        let inside = r(EDGE, EDGE, cx.w - 2.0 * EDGE, cx.hh - 2.0 * EDGE);
        let seen = h.cam.project(mark.pos + Vec3::Y * OVER, h.size).map(|p| vec2(p.x, p.y) / cx.p.u);
        let on_it = seen.filter(|p| mark.near && inside.has(*p));
        let kept = cx.p.alpha;
        cx.p.alpha *= 1.0 - h.scope.clamp(0.0, 1.0);
        match on_it {
            Some(at) => {
                cx.p.alpha *= ((at - middle).length() / AIM).clamp(0.35, 1.0);
                self.loot_disc(cx, at - vec2(0.0, DISC + 13.0), vec2(0.0, 1.0), &mark);
            }
            None => {
                let run = vec2(mark.pos.x - h.player_pos.x, mark.pos.z - h.player_pos.z);
                let way = on_dial(bearing(Vec2::ZERO, run) - heading(h.yaw));
                self.loot_disc(cx, middle + way * RING, way, &mark);
            }
        }
        cx.p.alpha = kept;
    }

    /// The disc with the locker in it, a point in the direction `way`, and the distance on the other side.
    fn loot_disc(&self, cx: &mut Cx, at: Vec2, way: Vec2, mark: &LootMark) {
        let beat = self.pulse(cx.h.time, 0.8);
        cx.p.disc(at, DISC + 3.0 + 7.0 * beat, 2.4, 0.0, fade(pal::AMBER, 0.55 * (1.0 - beat)));
        let across = vec2(-way.y, way.x);
        let point = |grow: f32| {
            let foot = at + way * (DISC - 4.0);
            let half = across * (10.0 + grow);
            [at + way * (DISC + 11.0 + grow * 1.6), foot + half, foot - half]
        };
        cx.p.poly(&point(2.0), fade(pal::DEEP, 0.85));
        cx.p.poly(&point(0.0), pal::AMBER);
        cx.p.disc(at, DISC + 2.0, 0.0, 0.0, fade(pal::DEEP, 0.85));
        cx.p.disc(at, DISC, 0.0, 0.0, pal::AMBER);
        cx.p.icon_w(Icon::Locker, at, 25.0, pal::DEEP);
        let style = T::label(19.0).col(pal::TEXT);
        let words = format!("{} m", mark.metres.max(0.0).round() as i32);
        let width = cx.p.tw(style, &words) + 16.0;
        // above the disc, but below it when the point goes up
        let y = if way.y < -0.5 { at.y + DISC + 7.0 } else { at.y - DISC - 31.0 };
        let q = r(at.x - width * 0.5, y, width, 24.0);
        cx.p.shape(q, Bx { cut: 7.0, top: fade(pal::INK, 0.82), bot: fade(pal::INK, 0.82), ..Bx::S });
        cx.p.textc(style, q.x + 8.0, q.cy(), &words);
    }
}
