//! Small drawings of the shop: the chit, the picture in a row, the stamp on what was just bought, and numbers
//! that count. Nothing here knows about stock or prices; `shop.rs` decides what is drawn where.
use crate::draw::*;
use crate::emote_wheel::figure;
use crate::motion::{ease, SLOW};
use pal_core::scene::UiTex;
use pal_core::{vec2, ware_atlas, Rarity, Vec2, Ware, WareRow, WareState};

const BRASS: Col = hex(0xF0982A);
const BRASS_LIGHT: Col = hex(0xFFD98A);
const BRASS_EDGE: Col = hex(0xFFF2CF);
const BRASS_DARK: Col = hex(0x8A4A12);
const BRASS_STAMP: Col = hex(0x9A5414);
const BRASS_HOLE: Col = hex(0x6E3A10);
/// Share of its light that a tile keeps at its foot: 6 to 10 L* less than at the top (docs/POLISH.md, "Slot row", 4).
const FOOT: f32 = 0.87;
/// The stakes that count the rarity: ink of the weapon bar, design units.
const STAKE_INK: Col = hex(0x131C33);
const STAKE_WIDE: f32 = 4.5;
const STAKE_HIGH: f32 = 15.0;
/// Seconds a balance takes to reach its new value.
const COUNT_TIME: f32 = 0.55;

/// "1240" as "1,240".
pub(crate) fn grouped(number: u32) -> String {
    let digits = number.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A brass token `size` high with one clipped corner, a hole and two stakes stamped into it.
pub(crate) fn chit(p: &mut Painter, centre: Vec2, size: f32, alpha: f32) {
    let wide = size * 0.80;
    let tag = r(centre.x - wide * 0.5, centre.y - size * 0.5, wide, size);
    let cut = size * 0.30;
    p.shape(tag.mv(size * 0.05, size * 0.10), Bx { cut, ..flat(fade(BRASS_DARK, alpha)) });
    p.shape(tag, Bx { cut, top: fade(BRASS_LIGHT, alpha), bot: fade(BRASS, alpha), ..Bx::S });
    p.rect(r(tag.x, tag.y, wide - cut, size * 0.06), 0.0, fade(BRASS_EDGE, alpha));
    p.circle(vec2(tag.x + size * 0.24, tag.y + size * 0.27), size * 0.09, fade(BRASS_HOLE, alpha));
    let foot = tag.b() - size * 0.16;
    p.stakes(tag.x + size * 0.20, foot, 2, size * 0.13, size * 0.10, size * 0.38, fade(BRASS_STAMP, alpha));
}

/// Height of a person's whole picture against the width of its field, and the share of it that is shown: head to
/// thigh. The head sells an outfit, so it is large.
const FIGURE_HIGH: f32 = 2.5;
const FIGURE_SHOWN: f32 = 0.74;
/// Things on narrow tiles stand this share of their side further down and left, clear of the word "New".
const NARROW_ASIDE: f32 = 0.06;
/// A gesture's figure against the height of its field, and how far below the middle it stands: clear of "New".
const GESTURE_HIGH: f32 = 0.80;
const GESTURE_LOW: f32 = 0.05;
/// Side of a wing's picture against the height of a wide field. The picture is empty above and below the wing.
const WING_WIDE: f32 = 1.5;

/// The painted picture. The sheet names what can be worn by its number, the profile by its own id; back pieces
/// count from 1 when they are worn and from 0 on the sheet.
fn painted(row: &WareRow) -> Option<ware_atlas::Cell> {
    match row.ware {
        Ware::Outfit(n) => ware_atlas::cell(&format!("outfit.{n}")),
        Ware::Pickaxe(n) => ware_atlas::cell(&format!("pickaxe.{n}")),
        Ware::Glider(n) => ware_atlas::cell(&format!("glider.{n}")),
        Ware::Back(n) => ware_atlas::cell(&format!("back.{}", n.checked_sub(1)?)),
        Ware::OutfitColours(_) | Ware::Paint(_) => ware_atlas::cell(row.id),
        Ware::Gesture(_) => None,
    }
}

/// The picture of a thing, as large as fits into `field`.
pub(crate) fn picture(p: &mut Painter, field: R, row: &WareRow, alpha: f32) {
    let side = field.w.min(field.h * 1.25);
    if let Some(cell) = painted(row) {
        let mut uv = ware_atlas::uv(cell);
        let place = match row.ware {
            // cut off at the thigh: the picture stands on the lower edge of its field, and in a narrow field its
            // empty sides are left out
            Ware::Outfit(_) => {
                let whole = (field.h / FIGURE_SHOWN).min(field.w * FIGURE_HIGH);
                let (wide, high) = (whole.min(field.w), whole * FIGURE_SHOWN);
                let left_out = (uv[2] - uv[0]) * (1.0 - wide / whole.max(1.0)) * 0.5;
                (uv[0], uv[2]) = (uv[0] + left_out, uv[2] - left_out);
                uv[3] = uv[1] + (uv[3] - uv[1]) * FIGURE_SHOWN;
                r(field.cx() - wide * 0.5, field.b() - high, wide, high)
            }
            // alone on a wide tile
            Ware::Glider(_) if field.w > field.h * 2.0 => {
                let side = field.h * WING_WIDE;
                r(field.cx() - side * 0.5, field.cy() - side * 0.5, side, side)
            }
            // a wing lies across its picture and leaves the upper and lower edge free
            Ware::Glider(_) | Ware::Paint(_) => r(field.cx() - side * 0.5, field.cy() - side * 0.5, side, side),
            Ware::Pickaxe(_) | Ware::Back(_) | Ware::OutfitColours(_) | Ware::Gesture(_) => {
                let side = side.min(field.h);
                r(field.cx() - side * 0.5, field.cy() - side * 0.5, side, side)
            }
        };
        let narrow = field.w < field.h * 1.6 && !matches!(row.ware, Ware::Outfit(_));
        let aside = if narrow { place.w * NARROW_ASIDE } else { 0.0 };
        p.image(UiTex::Wares, place.mv(-aside, aside), uv, fade(pal::WHITE, alpha));
        return;
    }
    match (row.ware, row.colours) {
        // the same figure as on the wheel and in the Locker
        (Ware::Gesture(gesture), _) => {
            let middle = field.c() + vec2(0.0, field.h * GESTURE_LOW);
            figure(p, gesture, middle, field.h * GESTURE_HIGH, fade(pal::CHALK, alpha));
        }
        (Ware::Paint(id), Some(colours)) if is_canvas(id) => {
            canvas(p, r(field.cx() - side * 0.5, field.cy() - side * 0.4, side, side * 0.8), colours, alpha);
        }
        (_, Some([main, trim])) => {
            let (wide, high) = (side * 0.5, side * 0.6);
            let can = r(field.cx() - wide * 0.5, field.cy() - high * 0.5, wide, high);
            p.shape(can, Bx { cut: wide * 0.2, ..flat(fade(opaque(main), alpha)) });
            p.rect(r(can.x, can.b() - high * 0.28, wide, high * 0.28), 0.0, fade(opaque(trim), alpha));
        }
        (_, None) => large_name(p, field, &row.name, alpha),
    }
}

/// Stands in for a missing picture. A symbol would look the same on every tile.
pub(crate) fn large_name(p: &mut Painter, field: R, name: &str, alpha: f32) {
    const LARGEST: f32 = 27.0;
    const STEP: f32 = 0.94;
    let longest = name.split(' ').map(|word| p.tw(T::label(LARGEST), word)).fold(1.0, f32::max);
    let mut style = T::label(LARGEST * (field.w * 0.88 / longest).min(1.0)).mid().col(fade(pal::CHALK, alpha));
    let mut lines = p.lines(style, field.w * 0.90, name);
    // many lines: smaller, until they fit the height as well
    while lines.len() as f32 * style.size * 1.15 > field.h && style.size > 8.0 {
        style.size *= STEP;
        lines = p.lines(style, field.w * 0.90, name);
    }
    let high = style.size * 1.15;
    let first = field.cy() - high * (lines.len() as f32 - 1.0) * 0.5;
    for (index, line) in lines.iter().enumerate() {
        p.textc(style, field.cx(), first + high * index as f32, line);
    }
}

/// Colours for the glider, as opposed to other paint.
pub(crate) fn is_canvas(id: &str) -> bool {
    id.contains("glider")
}

/// The glider seen from a little below, as it is built: six cells of cloth in an arch, one of them in the
/// second colour, an ink band along the nose, lines down to one ring and the bar.
fn canvas(p: &mut Painter, q: R, [main, trim]: [[u8; 3]; 2], alpha: f32) {
    const CELLS: usize = 6;
    const ODD: usize = 4;
    const STRIPS: usize = 4;
    let (half, depth, rise) = (q.w * 0.47, q.h * 0.36, q.h * 0.24);
    let crown = q.y + q.h * 0.08;
    // the arch leans a little, so that it is a thing in the air and no diagram
    let edge = |along: f32| {
        let across = along / CELLS as f32 * 2.0 - 1.0;
        vec2(q.cx() + across * half, crown + rise * across * across + across * q.h * 0.05)
    };
    let hem = |along: f32| {
        let across = along / CELLS as f32 * 2.0 - 1.0;
        let billow = (along.fract() * std::f32::consts::PI).sin() * q.h * 0.045;
        let low = edge(along).y + depth * (1.0 - 0.30 * across * across) + billow;
        vec2(q.cx() + across * half * 0.90, low)
    };
    let ring = vec2(q.cx(), q.y + q.h * 0.80);
    let bar = q.w * 0.10;
    let line = (q.w * 0.006).max(1.0);
    let ink = fade(pal::INK, alpha);
    for pin in [0.0, 1.0, 2.0, 4.0, 5.0, 6.0] {
        p.line(hem(pin), ring, line, fade(ink, 0.75));
    }
    for side in [-1.0, 1.0] {
        p.line(ring, vec2(ring.x + side * bar, q.b() - q.h * 0.04), line * 1.6, ink);
    }
    let grip = r(ring.x - bar * 1.3, q.b() - q.h * 0.05, bar * 2.6, (q.h * 0.035).max(2.0));
    p.rect(grip, grip.h * 0.5, fade(hex(0xC9CED2), alpha));
    let band = fade(hex(0x24345C), alpha);
    for strip in 0..CELLS * STRIPS {
        let cell = strip / STRIPS;
        let colour = opaque(if cell == ODD { trim } else { main });
        let ends = [strip, strip + 1].map(|end| end as f32 / STRIPS as f32);
        // each cell is round: lit in its middle, darker towards the seams, the hem and the right
        let shade = |along: f32, low: f32| {
            let light = 0.20 - 0.62 * (along - cell as f32 - 0.42).abs() - 0.03 * cell as f32 - low;
            let towards = if light >= 0.0 { pal::WHITE } else { pal::DEEP };
            let toned = mix(colour, towards, light.abs());
            fade(toned, alpha)
        };
        let [a, b] = ends;
        let colours = [shade(a, 0.0), shade(b, 0.0), shade(b, 0.20), shade(a, 0.20)];
        p.quad4([edge(a), edge(b), hem(b), hem(a)], colours);
        p.quad4([edge(a), edge(b), edge(b).lerp(hem(b), 0.10), edge(a).lerp(hem(a), 0.10)], [band; 4]);
    }
}

/// Words for having and using a thing, by its kind.
pub(crate) struct Words {
    pub kind: &'static str,
    pub put_on: &'static str,
    pub take_off: &'static str,
    pub in_use: &'static str,
    /// What it does in a match: looks only, said for each kind.
    pub note: &'static str,
}

pub(crate) fn words(ware: Ware) -> Words {
    let of = |kind, put_on, take_off, in_use, note| Words { kind, put_on, take_off, in_use, note };
    match ware {
        Ware::Outfit(_) => of("Outfit", "Wear it", "Take it off", "Wearing it", "Changes how you look, nothing else."),
        Ware::OutfitColours(_) => of("Outfit colours", "Wear them", "Take them off", "Wearing them", "New colours, the same cut."),
        Ware::Pickaxe(_) => of("Pickaxe", "Carry it", "Put it away", "Carrying it", "Hits like every other pickaxe."),
        Ware::Glider(_) => of("Glider", "Fly it", "Put it away", "Flying it", "Flies like every other glider."),
        Ware::Back(_) => of("Worn on the back", "Wear it", "Take it off", "Wearing it", "Holds no more than any other."),
        Ware::Gesture(_) => of("Gesture", "Put it on the wheel", "Take it off the wheel", "On your wheel", "Says it without words."),
        Ware::Paint(id) if is_canvas(id) => of("Glider canvas", "Fly it", "Take it off", "Flying it", "Cloth for the glider you start with."),
        Ware::Paint(_) => of("Paint", "Use it", "Take it off", "Using it", "Colour only."),
    }
}

/// `style`, smaller if `words` would be wider than `width`.
pub(crate) fn fitted(p: &Painter, mut style: T, width: f32, words: &str) -> T {
    style.size *= (width / p.tw(style, words).max(1.0)).min(1.0);
    style
}

/// The ground of a tile: the colour of its rarity, a little deeper towards the foot, nothing else on it.
pub(crate) fn ground(p: &mut Painter, area: R, rarity: Rarity, cut: f32) {
    let top = opaque(rarity.color());
    p.shape(area, Bx { cut, top, bot: deeper(top), ..Bx::S });
}

/// The same hue at the foot of a tile.
fn deeper([red, green, blue, alpha]: Col) -> Col {
    let toned = |channel: u8| (f32::from(channel) * FOOT) as u8;
    [toned(red), toned(green), toned(blue), alpha]
}

/// One to five small stakes at the upper left of a tile, drawn as in the weapon bar: the rarity for everybody who
/// cannot go by the colour. Shop and Locker call this after the picture, so that nothing stands in front of it.
/// They are pale on a `dimmed` tile, where ink could not be seen.
pub(crate) fn rarity_stakes(p: &mut Painter, area: R, rarity: Rarity, dimmed: bool) {
    let count = rarity as usize + 1;
    let colour = if dimmed { fade(pal::CHALK, 0.72) } else { STAKE_INK };
    p.stakes(area.x + 10.0, area.y + 10.0 + STAKE_HIGH, count, STAKE_WIDE, STAKE_WIDE, STAKE_HIGH, colour);
}

/// What is worth knowing about a thing beside its sentence. For a glider: how it opens, as `pal_gear` builds it.
pub(crate) fn note(ware: Ware) -> &'static str {
    match ware {
        Ware::Glider(2) => "The strips run out one after the other.",
        Ware::Glider(3) => "Springs open at once. The slates clatter.",
        Ware::Glider(5) => "Opens face to face, then both wheels spin up.",
        Ware::Glider(6) => "Opens like a book, then the panes drop.",
        Ware::Glider(7) => "The prop clacks down through three notches.",
        Ware::Glider(9) => "Both fans sweep out from the mast.",
        ware => words(ware).note,
    }
}

/// Thin ink inside the frame of a chosen tile, so that the coral stands out from an orange ground too.
pub(crate) fn frame_ink(p: &mut Painter, area: R, cut: f32) {
    p.shape(area.grow(-2.5), Bx { cut: cut - 1.0, border: 1.6, ..flat(pal::INK) });
}

/// One line at the foot of a tile: the price, what is missing, whose it is, or how it is earned.
pub(crate) fn tile_state(p: &mut Painter, x: f32, line: f32, row: &WareRow, scale: f32) {
    let soft = T::label(17.0 * scale).col(fade(pal::TEXT, 0.84));
    let words = match &row.state {
        WareState::Buy | WareState::Short(_) => {
            let size = 16.0 * scale;
            chit(p, vec2(x + size * 0.5, line), size, 1.0);
            let ink = if row.state == WareState::Buy { pal::AMBER } else { fade(pal::TEXT, 0.70) };
            p.textc(T::label(20.0 * scale).col(ink), x + size + 7.0, line, &grouped(row.price));
            return;
        }
        WareState::Owned => "Yours",
        WareState::Worn => words(row.ware).in_use,
        WareState::Earned(how) => {
            p.textc(soft, x, line, how);
            return;
        }
    };
    p.icon(crate::icons::Icon::Check, vec2(x + 8.0 * scale, line), 17.0 * scale, pal::HEALTH);
    p.textc(soft.col(pal::CHALK), x + 22.0 * scale, line, words);
}

/// The word that comes down on something just bought, `age` seconds ago.
pub(crate) fn stamp(p: &mut Painter, at: Vec2, age: f32, still: bool, word: &str) {
    let landed = if still { 1.0 } else { ease(age / SLOW) };
    let height = 34.0 * (1.0 + 0.5 * (1.0 - landed));
    let alpha = p.alpha;
    p.alpha = alpha * landed;
    p.plate(at.x, at.y, height, 0.5, word);
    p.alpha = alpha;
}

/// A number that counts to its new value, for the balance in the bar.
#[derive(Clone, Copy)]
pub(crate) struct Counter {
    from: u32,
    to: u32,
    age: f32,
}

impl Counter {
    /// Stands at `value`.
    pub fn at(value: u32) -> Counter {
        Counter { from: value, to: value, age: COUNT_TIME }
    }

    /// Moves on by `dt` seconds towards `value` and returns what to show.
    pub fn follow(&mut self, value: u32, dt: f32, still: bool) -> u32 {
        if value != self.to {
            *self = Counter { from: self.shown(), to: value, age: 0.0 };
        }
        self.age = if still { COUNT_TIME } else { (self.age + dt).min(COUNT_TIME) };
        self.shown()
    }

    fn shown(&self) -> u32 {
        let way = f64::from(self.to) - f64::from(self.from);
        (f64::from(self.from) + way * f64::from(ease(self.age / COUNT_TIME))).round() as u32
    }
}

fn opaque([red, green, blue]: [u8; 3]) -> Col {
    [red, green, blue, 255]
}

/// A box in one colour.
pub(crate) fn flat(colour: Col) -> Bx {
    Bx { top: colour, bot: colour, ..Bx::S }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CIE lightness of an sRGB colour, 0 to 100.
    fn lightness([red, green, blue, _]: Col) -> f32 {
        let linear = |channel: u8| {
            let share = f32::from(channel) / 255.0;
            if share <= 0.04045 { share / 12.92 } else { ((share + 0.055) / 1.055).powf(2.4) }
        };
        let light = 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue);
        116.0 * light.cbrt() - 16.0
    }

    #[test]
    fn a_tile_stays_bright_to_its_foot() {
        for rarity in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary] {
            let top = opaque(rarity.color());
            let drop = lightness(top) - lightness(deeper(top));
            assert!((5.0..=10.0).contains(&drop), "{rarity:?} falls by {drop}");
        }
    }

    #[test]
    fn thousands_are_grouped() {
        let cases = [(0, "0"), (40, "40"), (999, "999"), (1_240, "1,240"), (1_000_000, "1,000,000")];
        for (number, words) in cases {
            assert_eq!(grouped(number), words);
        }
    }

    #[test]
    fn a_counter_arrives_exactly_and_never_overshoots() {
        let mut counter = Counter::at(1_240);
        let mut last = 1_240;
        for _ in 0..60 {
            let shown = counter.follow(1_040, 1.0 / 60.0, false);
            assert!((1_040..=last).contains(&shown));
            last = shown;
        }
        assert_eq!(last, 1_040);
        assert_eq!(counter.follow(3, 0.0, true), 3);
        assert_eq!(counter.follow(u32::MAX, 0.0, true), u32::MAX);
    }
}
