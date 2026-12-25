//! The paint of the three salvagers Tidewright, Kilnhand and Weatherglass (outfits 1 to 3). Shapes, faces and base colours
//! belong to the characters (pal_character/src/body_set_b.rs, body_heads.rs); here is only what is too fine for the mesh:
//! skin, strands, weave, grain, wear and dirt.
#[path = "skin.rs"]
mod living;

use super::*;
use pal_character::{
    face::Head,
    heads,
    rig::{Kit, Part as Shape},
    set_b,
};
use std::sync::Arc;

type Field = Arc<dyn Fn(Vec3) -> f32 + Send + Sync>;

const SOIL: u32 = 0x4c3b28;
const GREASE: u32 = 0x33261c;

/// What a part is made of; decides its look and how many texels it gets.
#[derive(Clone, Copy, PartialEq)]
enum Stuff {
    Head,
    Skin,
    Hair,
    Eye,
    /// Eyebrows: short hairs without any gloss.
    Brow,
    /// Lid, lash and teeth: painted by the mesh.
    Plain,
    Canvas,
    WaxedCotton,
    /// The white shoulder cape: like waxed cotton, but dull and with deep folds, or the sun leaves only a white patch.
    WhiteCape,
    Wool,
    ThinCotton,
    Knit,
    Leather,
    ThickLeather,
    /// Buckles, tools, buttons, straps: every material by its own rule.
    Gear,
}

/// The table: outfit and part name to material.
fn stuff(outfit: usize, part: &str) -> Stuff {
    match (outfit, part) {
        (_, "head") => Stuff::Head,
        (_, "eye") => Stuff::Eye,
        (_, "brow") => Stuff::Brow,
        (_, "lid" | "lash" | "teeth") => Stuff::Plain,
        (_, "hair" | "hair_cap" | "beard") => Stuff::Hair,
        (_, "hands") => Stuff::Skin,
        (_, "trousers") | (1, "shirt") => Stuff::Canvas,
        (1, "coat" | "coat_seam" | "flap" | "flap_trim") => Stuff::WaxedCotton,
        (3, "cape" | "cape_seam") => Stuff::WhiteCape,
        (2, "shirt") | (3, "coat") => Stuff::Wool,
        (2, "wrap" | "wrap_tails") => Stuff::ThinCotton,
        (3, "socks" | "collar") => Stuff::Knit,
        (2, "apron" | "apron_tail" | "straps") => Stuff::ThickLeather,
        (_, "boots" | "arms_gloves") => Stuff::Leather,
        _ => Stuff::Gear,
    }
}

/// Texels per metre, 1 = the average of the figure.
fn density(stuff: Stuff) -> f32 {
    match stuff {
        Stuff::Head => 1.9,
        Stuff::Hair => 1.7,
        Stuff::Eye | Stuff::Brow | Stuff::Plain => 1.6,
        Stuff::Skin => 1.3,
        Stuff::Gear => 1.1,
        _ => 0.95,
    }
}

/// Outfit `slot` (1 to 3) as a hero asset with its pack name.
pub fn salvager(slot: usize) -> (Hero<'static>, String) {
    let head: Arc<Head> = Arc::new(Head::new(heads::face(slot)));
    let grown = Arc::new(heads::grow(slot, &mut Kit::default()).1);
    let sculpt: Vec<(&'static str, Field)> = set_b::shapes(slot);
    let parts = pal_character::build(slot).parts;
    // the finer form belongs to the largest piece of a name; soles, laces and turn-ups beside it are their own surface
    let main = |name: &str| parts.iter().enumerate().filter(|(_, p)| p.name == name).max_by_key(|(_, p)| p.m.tris()).map(|(i, _)| i);
    let shaped: Vec<(usize, Field)> = sculpt.into_iter().filter_map(|(name, field)| Some((main(name)?, field))).collect();
    let mut hero = Hero::new(&format!("outfit/{slot}"), 2048);
    for (i, Shape { m, name, .. }) in parts.into_iter().enumerate() {
        let stuff = stuff(slot, name);
        let look = match stuff {
            Stuff::Head => skin(head.clone(), slot),
            Stuff::Hair => strands(grown.clone(), slot),
            _ => sewn(cloth_or_gear(stuff).with(hold), slot, name),
        };
        let field = shaped.iter().find(|s| s.0 == i).map(|s| s.1.clone());
        let source = field.map_or(Src::Own, |f| Src::field(move |p| f(p)));
        // two eyes or flaps share a name: the number keeps them apart in the report
        let mut part = Part::new(&format!("{name}_{i}"), m, source).reach(0.008).density(density(stuff)).look(look);
        if matches!(stuff, Stuff::Head | Stuff::Skin) {
            part = part.hard(180.0, 0.0);
        }
        if stuff == Stuff::Head {
            part = part.cost(|p| if Head::local(p).z < -0.02 { 0.10 } else { 8.0 });
        }
        hero = hero.part(part);
    }
    (hero, format!("outfit_{slot}"))
}

/// The face as its author painted it, plus everything finer than the mesh.
fn skin(head: Arc<Head>, slot: usize) -> Look<'static> {
    let paint = move |s: &Surf, o: &mut Px| {
        let (colour, cover) = head.fine_paint(s.p, s.gn);
        o.col = o.col.lerp(colour, cover);
        let q = head.own(s.p);
        if slot == 3 {
            // forty summers on ladders: sunburn over nose and cheekbones, three days without a razor
            let burnt = (-((vec3(q.x.abs(), q.y, q.z) - vec3(0.030, -0.018, 0.086)) / vec3(0.030, 0.012, 0.030)).length_squared()).exp();
            o.col = o.col.lerp(o.col * vec3(1.00, 0.76, 0.72), 0.26 * burnt * (0.6 + 0.8 * noise3(s.p * 130.0, 95)));
            let jaw = smoothstep(-0.040, -0.062, q.y + 0.18 * (q.x.abs() - 0.03).max(0.0)) * smoothstep(-0.005, 0.02, q.z) * smoothstep(-0.140, -0.100, q.y);
            let lip = if q.x.abs() < 0.028 && q.z > 0.07 { (-((q.y + 0.056) / 0.006).powi(2)).exp() } else { 0.0 };
            let mouth = (-(((q.y + 0.071) / 0.008).powi(2) + (q.x / 0.026).powi(2))).exp();
            living::stubble(q, hex(0x6f5a40), (0.75 * jaw).max(0.9 * lip) * (1.0 - mouth), o);
        }
        living::surface(q, s.p, head.lines(q, false), [0.0, 0.34, 0.30, 0.12][slot], o);
    };
    Look::mesh(vec![], 0.70, 0.0).with(paint).light(0.32)
}

/// Strands along the flow of the hair. The mesh's colours stay: dark roots, light tips, grey in a beard.
fn strands(grown: Arc<pal_character::hair::Grown>, slot: usize) -> Look<'static> {
    let paint = move |s: &Surf, o: &mut Px| {
        let (_, along, across, lock) = grown.flow(s.p);
        let id = lock as f32;
        let drift = (noise2(vec2(along * 5.0, id * 7.3), 31) - 0.5) * 0.0024;
        let fine = noise2(vec2((across + drift) * 900.0, along * 4.0 + id * 13.7), 32) - 0.5;
        let broad = noise2(vec2((across + drift) * 420.0, along * 2.2 + id * 5.1), 33) - 0.5;
        let gap = 1.0 - smoothstep(0.1, 0.7, s.ao);
        // plain lighter and darker: `tint` would pull dark hair towards grey
        o.col *= 1.0 + fine * 0.40 + broad * 0.26 - gap * 0.34;
        let q = Head::local(s.p);
        if slot == 1 && q.z > 0.03 && q.y < -0.080 {
            // three grey streaks in the beard, each its own width
            let sway = 0.0035 * (noise2(vec2(q.y * 60.0, 0.5), 34) - 0.5);
            let streak = |x: f32, w: f32| smoothstep(w, 0.4 * w, (q.x - x - sway).abs());
            let grey = streak(-0.017, 0.0052).max(streak(0.002, 0.0070)).max(streak(0.021, 0.0042)) * smoothstep(-0.080, -0.094, q.y);
            o.col = o.col.lerp(hex(0x9d958b) * (0.86 + 0.5 * fine), 0.80 * grey);
        }
        if slot == 3 {
            // bleached by the sun towards the tips
            o.col = o.col.lerp(hex(0xcdb084), 0.38 * smoothstep(0.35, 1.0, along) * (0.6 + 0.8 * (fine + 0.5)));
        }
        o.ao = lerp(0.45, 1.0, s.ao);
        o.h += (fine + 0.6 * broad) * 0.00026;
        o.rough = (o.rough + fine * 0.12).min(0.96);
    };
    // dark curls scatter the sun: with a sheen they look grey
    let calm = if slot == 3 { 0.74 } else { 0.90 };
    Look::mesh(vec![], calm, 0.0).light(0.6).with(paint)
}

/// Wear and dirt may shade a part, not repaint it: far from the colour of the mesh they are pulled back, so the figure keeps
/// its colours where the game changes to the small mesh.
fn hold(s: &Surf, o: &mut Px) {
    let light = |c: Vec3| c.dot(vec3(0.30, 0.59, 0.11)).max(0.004);
    let (own, now) = (light(s.vc), light(o.col));
    let (most, least) = (own * 1.12 + 0.010, own * 0.84);
    o.col *= if now > most { (most / now).powf(0.9) } else if now < least { (least / now).powf(0.6) } else { 1.0 };
}

/// Seams a tailor would sew: down the outside of the legs, down the sides of the body, and a double row above a hem.
fn sewn(look: Look<'static>, outfit: usize, part: &str) -> Look<'static> {
    // thread colour, how far out the side seam lies, height of the hem in metres
    let (thread, side, hem) = match (outfit, part) {
        (1, "trousers") => (0xb9a57c, 0.125, 0.326),
        (1, "coat") => (0x14605f, 0.150, 0.928),
        (2, "trousers") => (0x8c8a94, 0.125, 0.0),
        (2, "shirt") => (0x4c2239, 0.150, 0.0),
        (3, "trousers") => (0x7d552f, 0.125, 0.500),
        (3, "coat") => (0xd8c25a, 0.150, 0.950),
        _ => return look,
    };
    let below_arm = 1.26;
    let look = look.thread(move |p| (p.x.abs() > side && p.y < below_arm).then_some((p.z - 0.008, p.y)), Stitch::felled(thread));
    look.thread(move |p| (hem > 0.0 && p.x.abs() < 0.30).then(|| (p.y - hem, p.x.atan2(p.z) * 0.15)), Stitch::double(thread))
}

/// Everything worn. The colour is always the mesh's own.
fn cloth_or_gear(stuff: Stuff) -> Look<'static> {
    let base = |rough: f32| Look::mesh(vec![], rough, 0.0);
    match stuff {
        Stuff::Canvas => base(0.90).mottle(0.14, 0.18, 6).light(0.6).fade(0.40).weave(Weave::Plain, 0.0046, 0.55).dirt(SOIL, 0.45),
        Stuff::WaxedCotton => base(0.70).mottle(0.20, 0.12, 8).light(0.5).weave(Weave::Plain, 0.0046, 0.50).nap(0.20, 5).fade(0.30).dirt(SOIL, 0.45),
        Stuff::Wool => base(0.94).mottle(0.16, 0.10, 4).light(0.6).weave(Weave::Twill, 0.0044, 0.62).nap(0.50, 5).fade(0.25).dirt(SOIL, 0.35),
        Stuff::ThinCotton => base(0.88).mottle(0.12, 0.08, 3).light(0.7).weave(Weave::Plain, 0.0038, 0.40).fade(0.35).dirt(SOIL, 0.40),
        Stuff::Knit => base(0.94).mottle(0.18, 0.05, 2).light(0.8).weave(Weave::Knit, 0.0052, 0.60).fade(0.35).dirt(SOIL, 0.40),
        Stuff::Leather => base(0.55).mottle(0.28, 0.06, 5).hide(0.0034, 0.35).light(0.8).fade(0.45).dust(0xb09a76, 0.0, 0.12, 0.45).dirt(GREASE, 0.55),
        Stuff::ThickLeather => base(0.62).mottle(0.34, 0.09, 7).hide(0.0060, 0.50).light(0.8).fade(0.55).scuffs(0xd9a27c, 0.05, 0.35, 3).dirt(GREASE, 0.55),
        Stuff::WhiteCape => base(0.88).mottle(0.20, 0.12, 8).light(0.95).weave(Weave::Plain, 0.0046, 0.55).nap(0.20, 5).fade(0.20).dirt(SOIL, 0.50),
        Stuff::Eye => base(0.12),
        Stuff::Brow => base(0.92),
        Stuff::Plain => base(0.62),
        _ => gear(),
    }
}

/// Small things carry several materials: each by its own rule.
fn gear() -> Look<'static> {
    Look::mesh(vec![], 0.70, 0.0)
        .on(Mat::Fabric, Look::new(0, 0.88, 0.0).mottle(0.16, 0.05, 6).light(0.7).weave(Weave::Plain, 0.0030, 0.30).dirt(SOIL, 0.50))
        .on(Mat::Leather, Look::new(0, 0.58, 0.0).mottle(0.30, 0.05, 5).hide(0.0034, 0.38).light(0.8).fade(0.50).dirt(GREASE, 0.60))
        .on(Mat::MetalBare, Look::new(0, 0.36, 0.95).mottle(0.30, 0.03, 5).light(0.7).brushed(0.5, 3).dirt(GREASE, 0.80))
        .on(Mat::WoodPainted, Look::new(0, 0.55, 0.0).mottle(0.25, 0.05, 5).light(0.9).timber(0x6b4a2c, 0.30, 4).dirt(SOIL, 0.60))
        .on(Mat::Rubber, Look::new(0, 0.80, 0.0).light(0.8).grain(0.002, 0.6, 3).dirt(SOIL, 0.40))
        .on(Mat::Plastic, Look::new(0, 0.30, 0.0).light(0.4))
        .on(Mat::Glass, Look::new(0, 0.08, 0.0))
}
