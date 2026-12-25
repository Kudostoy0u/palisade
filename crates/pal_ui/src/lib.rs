//! Immediate-mode HUD + menus producing a UiDrawList.
//!
//! **Start with** [`Ui`] ([`Ui::frame`] turns a `HudState` into a draw list and a list of `UiAction`), [`Painter`] (all drawing calls),
//! [`UiTextures`] (font, icons, map).
//!
//! **Not here:** reading the match: pal_app fills the `HudState`. Options are rows in pal_input (`prefs.rs`), not code here.
//!
//! # Contract for the renderer (`soft.rs` is the executable reference of exactly this maths)
//! * `verts` is a non-indexed triangle list in pixels (top-left origin), no culling, no depth. Draw `cmds` in order.
//!   Positions -> clip: `x/w*2-1, 1-y/h*2`. `mode`, `extra` are flat; `pos/uv/color/rect` interpolate linearly.
//! * Blend straight alpha **in sRGB-encoded space** (render the UI into a non-sRGB `bgra8Unorm` view, colours written as-is):
//!   `rgb = src.rgb*src.a + dst.rgb*(1-src.a)`. Textures are sampled as plain unorm (no sRGB decode).
//! * Sampler: linear, clamp-to-edge. Mips welcome on `Items`/`Map` (map is minified on the full map), not needed for `Font`/`Icons`.
//! * **Mode-0 vertices may appear inside a command bound to any texture** (they need none): switch on `mode` per vertex, not per command.
//! * `scissor` is x,y,w,h px and may exceed the target; clamp it (skip when empty).
//!
//!
//! [`FRAGMENT_MSL`] is that shader, ready to paste; `examples/gpu_check.rs` compares it with `soft.rs` on the GPU. Fields as used here:
//! * mode 0: `rect` = local position, half size; `extra` = corner radius, border width (0 = filled), edge softness, **clipped-corner size**
//!   (the corner at local +x,-y; the UI mirrors local coordinates for the other three).
//! * mode 1: `rect` = outline width, 0, screen px spanned by the 0..1 SDF range, outer halo softness (SDF units); `extra` = outline rgba.
//! * mode 3 (the moment face, `display.rs`) and mode 4 (a blow from one side, `moments.rs`): see the comments in [`FRAGMENT_MSL`].
//! * mode 2: `rect.z > 0` = multiply by the mode-0 mask (rounded, corner-clipped minimap); otherwise a plain tinted image.
//!
//! # Contract for the app
//! * `HudState.size` and `mouse` are pixels; `scale` = points->pixels (2 on Retina). Layout is authored for 1280x832 pt and scales with the window.
//! * Item sheet: 8 columns x [`ITEM_ROWS`] rows, square cells, cell = `ItemKind as usize`, transparent background.
//! * Slot numbers in `SwapSlots`/`DropSlot`/`selected`: 0 = pickaxe, 1..=5 = `slots[0..5]`.
//! * `damage_dirs`: positive relative yaw = attacker to the LEFT (same sign as actor yaw).
//! * Optional extras: [`Ui::keys`] (binding labels), [`Ui::set_pois`], [`Ui::scroll`] (map zoom), [`Ui::set_safe_area`], [`Ui::outfit`], [`Ui::outfit_names`], [`Ui::minimap_rotate`].
//! * Keyboard: forward arrows, Tab, Enter and Space as [`Nav`] through [`Ui::nav`] on every screen except `Playing`; key repeat is welcome.
//! * `HudState::item_names` gives the UI display names; `HudState::build_denied` flags a refused placement; `Settings::reduced_motion` stops movement.
//! * The scope overlay draws the black surround and reticle; the renderer only needs to blur/zoom the world.
pub mod display;
mod downed;
pub mod draw;
pub mod font;
#[cfg(target_os = "macos")] mod font_mac;
mod chat;
mod ending;
pub use downed::DownBeat; pub use ending::{Beats, Show};
mod home;
pub use scope::{Glass, Reticle, GLASS, RANGES, SHOULDERS};
mod hud;
mod lesson;
mod note;
pub use note::Note;
pub mod icons;
mod lobby;
pub use lobby::{locker_name, ShopStand, HOLD_TIME};
mod party;
mod map;
mod mode_picker;
mod moments;
mod screens;
mod shelf;
mod shop_art;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))] mod sign;
mod motion;
mod emote_marks; mod emote_wheel; pub use emote_wheel::emote_wheel_place; mod finds; mod loading; mod low_health; mod staff; mod cockpit; mod loot; mod buffer; mod second_ring; mod supply; mod options; mod rack; mod rose; mod scope; mod tackle; mod team; mod tips; mod wheel;
pub mod soft;
use draw::*;
use motion::*;
use pal_core::{scene::*, *};
use std::collections::HashMap;

/// Reference fragment shader. Needs `UO { float2 uv; float4 col; float4 rect; float4 extra [[flat]]; uint mode [[flat]]; }` and a linear clamp sampler `s_lin`.
pub const FRAGMENT_MSL: &str = r#"
static float ui_box(float2 p, float2 h, float r, float cut) {
    r = min(r, min(h.x, h.y)); float2 q = abs(p) - h + r; float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    return cut > 0 ? max(d, (p.x - p.y - (h.x + h.y - cut)) * 0.70710678) : d;
}
static float ui_cover(float d, float soft) { float t = saturate(0.5 - d / max(soft, 1.0)); return soft > 1.5 ? t * t * (3 - 2 * t) : t; }
// value noise on whole-number hashes, so the processor reference gives the same picture
static float ui_h(int2 p) { uint n = uint(p.x) * 374761393u + uint(p.y) * 668265263u; n = (n ^ (n >> 13)) * 1274126177u; return float((n ^ (n >> 16)) & 0xffffu) / 65535.0; }
static float ui_n(float2 p) { float2 i = floor(p), f = p - i; f = f * f * (3 - 2 * f); int2 k = int2(i); return mix(mix(ui_h(k), ui_h(k + int2(1, 0)), f.x), mix(ui_h(k + int2(0, 1)), ui_h(k + int2(1, 1)), f.x), f.y); }
// the same with straight sides: chips of enamel have corners
static float ui_c(float2 p) { float2 i = floor(p), f = p - i; int2 k = int2(i); return mix(mix(ui_h(k), ui_h(k + int2(1, 0)), f.x), mix(ui_h(k + int2(0, 1)), ui_h(k + int2(1, 1)), f.x), f.y); }
// mode 3, the moment face (display.rs): rect = place in cap heights, pixels per field range, paint front; extra = ink line, streak of light, wear (-1 side, -2 shadow), seed
static float4 ui_type(UO in, texture2d<float> tex, float v) {
    float4 c = in.col; float2 p = in.rect.xy; float d = v - 0.5, lean = p.x + p.y * 0.22, front = in.rect.w >= 1.5 ? 1 : smoothstep(0.0, 0.07, in.rect.w - ui_n(float2(3, p.y * 5)) * 0.35 - ui_n(float2(lean * 0.7, p.y * 34)) * 0.62);
    if (in.extra.z < -1.5) return float4(c.rgb, c.a * smoothstep(-0.48, 0.10, d) * front);
    if (in.extra.z < 0) return float4(c.rgb, c.a * saturate((d + in.extra.x) * in.rect.z + 0.5) * front);
    float2 o = 3.0 / float2(tex.get_width(), tex.get_height()); float2 g = float2(tex.sample(s_lin, in.uv + float2(o.x, 0)).r - tex.sample(s_lin, in.uv - float2(o.x, 0)).r, tex.sample(s_lin, in.uv + float2(0, o.y)).r - tex.sample(s_lin, in.uv - float2(0, o.y)).r);
    float lit = dot(g / max(length(g), 0.02), float2(0.447, 0.894)), rim = 1 - smoothstep(0.150, 0.185, d), big = smoothstep(8.0, 26.0, in.rect.z);
    float3 k = c.rgb * (1 + big * ((ui_n(float2(lean * 58, p.y * 9 + lean * 4)) - 0.5) * 0.055 + (ui_n(p * 2.3) - 0.5) * 0.09));
    k = lit > 0 ? mix(k, float3(1), rim * lit * 0.80) : mix(k, c.rgb * float3(0.56, 0.47, 0.50), -rim * lit * 0.85);
    float2 cp = float2(lean * 15, p.y * 11); float chip = ui_c(cp) * 0.62 + ui_c(float2(cp.x * 2.3 + cp.y, cp.y * 2.9 - cp.x)) * 0.38, at = 1.0 - in.extra.z * (0.02 + 0.52 * (1 - smoothstep(0.0, 0.24, d))); float under = smoothstep(at - 0.045, at - 0.03, chip) * big * step(0.01, in.extra.z); chip = smoothstep(at, at + 0.02, chip) * big * step(0.01, in.extra.z); k = mix(k, k + (1 - k) * 0.55, under * (1 - chip));
    k = mix(k, c.rgb * float3(0.34, 0.30, 0.36), chip * 0.85); float s = (lean - in.extra.y) / 0.17; k += (1 - k) * exp(-s * s) * 0.65;
    return float4(saturate(k), c.a * saturate(d * in.rect.z + 0.5) * front);
}
// mode 5, a stroke of marking paint: rect = along (in half widths), across -1..1, how far the brush is past this point, seed; extra = length, dryness of the end, opacity of the body
static float4 ui_brush(UO in) {
    float2 p = in.rect.xy; float z = in.rect.w, side = p.y < 0 ? 3.0 : 11.0, k = p.x / in.extra.x, hair = ui_n(float2(p.x * 0.16 + z, p.y * 9)) * 0.62 + ui_n(float2(p.x * 0.45, p.y * 23 + z)) * 0.38;
    float edge = 0.97 - 0.20 * ui_n(float2(p.x * 0.55 + z, side)) - 0.09 * ui_n(float2(p.x * 2.6, side + z)), body = 1 - smoothstep(edge - 0.05, edge, abs(p.y));
    float dry = max(smoothstep(0.45, 1.0, k) * in.extra.y, (1 - smoothstep(0.0, 1.1, p.x)) * 0.75), a = body * smoothstep(dry * 0.95 - 0.10, dry * 0.95 + 0.04, hair) * smoothstep(0.0, 0.30, in.rect.z - hair * 1.6) * smoothstep(0.0, 0.25, p.x + (hair - 0.5)) * (1 - smoothstep(0.985, 1.0, k));
    float3 c = in.col.rgb * (0.84 + 0.34 * hair); c = mix(c, float3(1), 0.22 * smoothstep(edge - 0.30, edge - 0.10, -p.y)); c *= 1 - 0.30 * smoothstep(edge - 0.34, edge, p.y); return float4(saturate(c), in.col.a * a * mix(in.extra.z, 1.0, smoothstep(0.55, 0.8, hair)));
}
// mode 4, a blow from one side (moments.rs): rect = place on the ring (+y = where it came from, 1 = the ring), strength, age 0..1; extra = half angle, thickness, seed, kind
static float4 ui_over(float4 d, float3 c, float a) { a = saturate(a); float o = a + d.a * (1 - a); return float4((c * a + d.rgb * d.a * (1 - a)) / max(o, 1e-4), o); }
// broken glass: x = how near the crack between two pieces, y = what this piece is like
static float2 ui_glass(float2 p) {
    float2 i = floor(p); float a = 9, b = 9, id = 0; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 k = int2(i) + int2(x, y); float2 q = i + float2(x, y) + 0.12 + 0.76 * float2(ui_h(k), ui_h(k + int2(57, 113))) - p; float d = abs(q.x) * 0.55 + length(q); if (d < a) { b = a; a = d; id = ui_h(k + int2(211, 37)); } else b = min(b, d); }
    return float2(b - a, id);
}
static float4 ui_blow(UO in) {
    float2 q = in.rect.xy; float r = length(q), ang = atan2(q.x, q.y), s = abs(ang) / in.extra.x, st = in.rect.z, age = in.rect.w, z = in.extra.z; if (s > 1.0) return float4(0);
    float x = (r - 1) / in.extra.y, wide = 1 - s * s, away = max(x, 0.0); bool gust = in.extra.w > 2.5 && in.extra.w < 3.5; if (gust) { float2 d = q / max(r, 0.001); wide = smoothstep(0.42, 0.74, ui_n(d * 2.6 + z + age * float2(1.3, -0.9)) * 0.7 + ui_n(d.yx * 5.7 + z) * 0.3) * smoothstep(0.02, 0.35, 3.14159 - abs(ang)); s = sqrt(max(1 - wide, 0.0)); } float3 c = in.col.rgb, deep = c * float3(0.46, 0.24, 0.34), hot = mix(c, float3(1, 0.96, 0.86), 0.90); float grain = ui_n(float2(ang * 26 + z, r * 21));
    // heat in the air, wide and without an edge
    float4 o = ui_over(float4(0), mix(deep, c, wide * 0.7), 0.62 * st * wide * wide * (x < 0 ? exp(-x * x * 16) : exp(-x * 0.85)) * (1 - age) * (0.80 + 0.4 * grain));
    if (in.extra.w > 0.5 && in.extra.w < 2.5) {
        bool gone = in.extra.w > 1.5; float2 g = ui_glass(float2(ang * (gone ? 9.5 : 13.0) + z, x * (gone ? 1.55 : 2.1) - age * (gone ? 1.5 : 0.35))); float gap = 0.05 + age * (gone ? 0.45 : 0.22), on = step(away * (gone ? 0.26 : 0.42) + s * s * 0.55 + age * 0.62, 0.25 + g.y * 0.85) * smoothstep(gap, gap + 0.05, g.x) * smoothstep(-0.20, -0.06, x);
        o = ui_over(o, c * float3(0.06, 0.20, 0.34), 0.58 * wide * wide * st * smoothstep(-0.10, 0.10, x) * exp(-away * (gone ? 0.9 : 1.1)) * (1 - age)); o = ui_over(o, mix(c * float3(0.40, 0.66, 0.84), hot, 0.10 + 0.55 * g.y * wide), on * (0.66 + 0.30 * g.y) * wide); o = ui_over(o, hot, on * (1 - smoothstep(gap + 0.05, gap + 0.15, g.x)) * wide * (1 - age * 0.6));
    } else {
        // a broad soft body, whole in the middle; towards the ends it frays into strands that run along the blow
        float torn = smoothstep(0.22, 0.92, s + age * 0.35), n = ui_n(float2(ang * 7.0 + z, age * 1.6)), reach = (0.75 + 1.5 * n) * (0.35 + 0.65 * wide) * (0.70 + 0.40 * st), far = away / max(reach, 0.02);
        float strand = ui_n(float2(x * 7.5 + z, ang * 3.2 + z)) * 0.55 + ui_n(float2(x * 19 + z * 2, ang * 6.5)) * 0.45, hold = smoothstep(torn * 0.82 - 0.10, torn * 0.82 + 0.10, strand + 0.02);
        float a = exp(-far * far * 1.7) * smoothstep(-0.34, 0.06, x + (grain - 0.5) * 0.10) * hold * smoothstep(0.0, 0.34, wide) * (0.86 + 0.28 * (grain - 0.5)) * (1 - age * 0.55); float3 lit = mix(c, hot, 0.55 * (1 - smoothstep(0.0, 0.45, far)) * wide * (1 - age));
        o = ui_over(o, mix(lit, deep, smoothstep(0.35, 1.5, far + 0.35 * s)), a * 0.95);
        // sparks of it leave outwards, few and quick
        float lean = ang * 34 + z * 3, tip = ui_n(float2(lean, 7)); tip = smoothstep(0.66, 0.92, tip); float fly = away - reach * (0.55 + 1.5 * age); o = ui_over(o, mix(c, hot, 0.35), tip * smoothstep(-0.55, -0.10, fly) * (1 - smoothstep(0.0, 0.16, fly)) * wide * wide * st * (1 - age) * 0.75);
    }
    // the edge itself: a hair at the ends, white hot only along its middle line
    float w = (0.05 + 0.24 * wide * wide * st) * (0.80 + 0.4 * ui_n(float2(ang * 5 + z * 5, 3))), y = x - w * 0.45, b = abs(y) / w, e = (1 - smoothstep(0.15, 1.0, b)) * smoothstep(0.10, 0.62, wide) * (in.extra.w > 3.5 ? 0.12 : gust ? 0.38 : 1.0);
    o = ui_over(o, mix(c, hot, saturate(1.25 - b * 1.5) * saturate(wide * 1.35 - age * 1.7 - 0.12 + st * 0.2)), e * (1 - age * 0.9));
    o.a *= in.col.a; return o;
}
fragment float4 ui_fs(UO in [[stage_in]], texture2d<float> tex [[texture(0)]]) {
    float4 c = in.col;
    if (in.mode == 0) {
        float d = ui_box(in.rect.xy, in.rect.zw, in.extra.x, in.extra.w); if (in.extra.y > 0) d = abs(d + in.extra.y * 0.5) - in.extra.y * 0.5;
        c.a *= ui_cover(d, in.extra.z); return c;
    }
    if (in.mode == 4) return ui_blow(in);
    if (in.mode == 5) return ui_brush(in);
    float4 t = tex.sample(s_lin, in.uv);
    if (in.mode == 3) return ui_type(in, tex, t.r);
    if (in.mode == 1) {
        float range = max(in.rect.z, 1e-3), fill = saturate((t.r - 0.5) * range + 0.5) * c.a, o = 0;
        if (in.extra.w > 0) o = smoothstep(0.5 - in.rect.x - max(in.rect.w, 1 / range), 0.5 - in.rect.x + 0.5 / range, t.r) * in.extra.w;
        float a = fill + (1 - fill) * o; return float4((c.rgb * fill + in.extra.rgb * (1 - fill) * o) / max(a, 1e-4), a);
    }
    c *= t; if (in.rect.z > 0) c.a *= ui_cover(ui_box(in.rect.xy, in.rect.zw, in.extra.x, in.extra.w), 1); return c;
}
"#;
/// Rows in the UiTex::Items sheet.
pub const ITEM_ROWS: u32 = item_atlas::ROWS;

pub struct UiTextures { /// R8 SDF glyph atlas
    pub font: (u32, u32, Vec<u8>), pub icons: Image }
/// Labels shown on keycaps. "LMB"/"RMB"/"MMB" draw a mouse.
#[derive(Clone, Debug)]
pub struct Keys { pub pickaxe: String, pub slots: [String; 5], /// wall, floor, ramp, pyramid
    pub pieces: [String; 4], pub build: String, pub edit: String, pub rotate: String, pub material: String, pub use_: String, pub reload: String, pub map: String, pub inventory: String, pub jump: String, pub menu: String, pub forward: String, pub fire: String, pub drop: String, pub aim: String, pub sprint: String, pub crouch: String, /// chooses in menus: a mouse button, or the controller's
    pub accept: String, /// one page back and forward in menus
    pub page_prev: String, pub page_next: String }
impl Default for Keys { fn default() -> Self { let s = |s: &str| s.to_string(); Keys { pickaxe: s("F"), slots: ["1", "2", "3", "4", "5"].map(s), pieces: ["Q", "Z", "X", "V"].map(s), build: s("B"), edit: s("G"), rotate: s("R"), material: s("RMB"), use_: s("E"), reload: s("R"), map: s("M"), inventory: s("TAB"), jump: s("SPACE"), sprint: s("SHIFT"), crouch: s("CTRL"), menu: s("ESC"), forward: s("W"), fire: s("LMB"), drop: s("H"), aim: s("RMB"), accept: s("LMB"), page_prev: s("Q"), page_next: s("E") } } }

/// Pointer state in design units.
#[derive(Clone, Copy, Default)]
pub(crate) struct Ptr { pub p: Vec2, pub down: bool, pub press: bool, pub release: bool }
pub(crate) struct Hist([f32; 64]);
impl Default for Hist { fn default() -> Self { Hist([0.0; 64]) } }
/// Keyboard steps for menus and overlays, see [`Ui::nav`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Nav { Up, Down, Left, Right, /// Tab
    Next, /// Shift+Tab
    Prev, /// Enter or Space
    Accept }
/// HUD animation state. Fields named *_k are linear 0..1 progress values, *_t seconds since something happened.
#[derive(Default)]
pub(crate) struct Anim {
    on: bool, hp: Bar, sh: Bar, buffer: Bar, buffer_full: f32, hp_n: Roll, sh_n: Roll, cell_t: [f32; 4], crack_t: [f32; 4], heal_t: f32, mag: Roll, reserve: Roll, res: [Roll; 3], res_t: [f32; 3], res_d: [i32; 3], cost: rack::Cost, kills: Roll, kills_t: f32, alive: Roll, alive_t: f32,
    sel: u8, sel_t: f32, last_slot: u8, raise: [f32; 6], had: [Option<(ItemKind, Option<Rarity>)>; 5], slot_t: [f32; 5], gone: [Option<(ItemKind, Option<Rarity>)>; 5], gone_t: [f32; 5],
    gap: f32, build_k: f32, piece: Option<PieceKind>, piece_k: [f32; 4], mat: u8, mat_k: [f32; 3], deny: f32, deny_t: f32, deny_why: Option<BuildRefusal>, storm_k: f32, low_k: f32, air_k: f32,
    prompt_k: f32, prompt: Option<WorldPrompt>, prog_k: f32, prog: Option<(String, f32)>, spec_k: f32, spec: String, spec_t: f32, edit_k: f32, edit: Option<EditView>, cell_k: Vec<f32>, hint_k: f32, hint: Option<hud::Hint>, legend_k: f32, legend: u8, squall_k: f32,
    end_k: f32, str_k: f32, str: Option<PieceStrength>, str_bar: Bar, alt: f32, sink: f32, hist: Hist, hist_i: usize }
#[derive(Default)]
pub enum ReelOverlay { #[default] Off, Hint, Library(Vec<(bool,String)>), Player(Option<String>) }
pub struct Ui {
    pub reel: ReelOverlay,
    pub media: [u8;2], pub media_changed: bool,
    pub inspect_zoom: f32, pub inspect_anchor: Vec2,
    /// Something was pressed that cannot be done now; read and cleared by `take_refused`.
    pub(crate) refused: bool,
    /// Name of a build that is not a release ("Preview 23:55 baa89609"), shown in the main menu. Empty in a release.
    pub build: String, /// waits over the menu for an answer; None = nothing to say
    pub note: Option<Note>, /// the player asked to see this file; the application opens it
    pub show_file: Option<String>, pub(crate) learn: lesson::State,
    pub(crate) font: font::Font, pub(crate) sheet: icons::IconSheet,
    pub keys: Keys, /// rotate the minimap so forward is up (default: north up)
    pub minimap_rotate: bool, /// metres from centre to edge
    pub minimap_range: f32, pub outfit: usize, pub outfit_names: Vec<String>, /// seconds since the outfit was changed, and which way
    pub(crate) outfit_t: f32, pub(crate) outfit_d: i8,
    /// scope holdover: drop angle per metre = gravity / (2 * speed^2) of the scoped projectile (default 260 m/s, 11 m/s^2)
    pub scope_drop: f32, /// the Items texture is the big sheet of `pal_core::item_atlas` (default: the old 8 x 3 one)
    pub new_items: bool, /// small key letters above slots and pieces: on for the first matches, then a setting
    pub key_hints: bool, /// the big moments (moments.rs) in the moment face, instead of the plain lines
    pub moments: bool, /// colours to exchange while drawing, for the colour vision setting, with all their shades; empty = none. The first three are opponents, health and shield: only those apply to the two bars
    pub recolour: Vec<([u8; 3], [u8; 3])>, /// the vertices of the health and shield bars: their dark green would pass for the green of a slot
    pub(crate) bars: std::ops::Range<usize>,
    safe: Option<[f32; 4]>, pub(crate) pois: Vec<(String, Vec2, bool)>,
    pub(crate) prev: Screen, pub(crate) screen_t: f32, pub(crate) ptr: Ptr, pub(crate) hot: HashMap<u32, [f32; 3]>, pub(crate) hovered: u32, pub(crate) held: u32, pub(crate) an: Anim,
    pub(crate) map_c: Vec2, pub(crate) map_z: f32, pub(crate) map_zt: f32, pub(crate) map_drag: Option<(Vec2, f32)>, pub(crate) wheel: f32, pub(crate) drag_slot: Option<u8>, pub(crate) contours: Vec<Vec<Vec2>>,
    /// how open the screen being drawn is (eased 0..1), and whether it is the one just left (drawn fading, inert)
    pub(crate) tk: tackle::State, fi: finds::Finds, pub(crate) wh: wheel::State, cockpit: cockpit::State, ew: emote_wheel::State, pub(crate) en: ending::State, pub(crate) en_tag: f32, pub(crate) open: f32, pub(crate) ghost: bool, leaving: Option<(Screen, f32)>, pub(crate) still: bool,
    navq: Vec<Nav>, pub(crate) foc: Vec<(u32, R, bool)>, foc_new: Vec<(u32, R, bool)>, pub(crate) focus: u32, pub(crate) foc_vis: bool, foc_r: Option<R>, foc_k: f32, pub(crate) primary: u32, pub(crate) fire: u32, pub(crate) adj: i32,
    pub(crate) load: loading::Loading, /// how solid the rose of the big map is, see rose.rs
    pub(crate) rose_k: f32, /// see chat.rs
    pub(crate) chat: chat::State, /// see lobby/mod.rs
    pub(crate) lobby: lobby::State, /// health of the mates by place, with what a hit just took
    pub(crate) mates: [motion::Bar; pal_core::PLACES], /// down and revive, see downed.rs
    pub(crate) dn: downed::State,
    /// reticle, fall of the round and sun for the scope (scope.rs); set it every frame while a scope is up
    pub glass: Glass,
    /// How far the scope is at its second magnification step, 0 to 1
    pub scope_step: f32,
    pub(crate) sway: scope::Sway, raises: scope::Raises,
    pub(crate) carry: Option<u8>, pub(crate) map_cur: Option<Vec2>, pub(crate) map_me: Vec2, pub(crate) map_kk: f32, pub(crate) map_half: Vec2, last_size: Vec2, last_mouse: Vec2, pub(crate) help: u32,
}
/// Frame context: everything is in design units.
pub(crate) struct Cx<'a, 'b> { pub h: &'a HudState, pub p: Painter<'b>, pub w: f32, pub hh: f32, /// safe insets l,t,r,b
    pub s: [f32; 4], pub act: Vec<UiAction>, pub dt: f32 }

/// The atlas of our own drawn alphabet. The letters of the system are never written to a file.
#[doc(hidden)]
pub fn font_atlas_file() -> Vec<u8> { let (f, px) = font::drawn(); font::encode(&f, &px) }

impl Ui {
    pub fn new() -> (Ui, UiTextures) {
        let ((font, fpx), (sheet, icons)) = rayon::join(font::build, icons::build); let tex = UiTextures { font: (font.w, font.h, fpx), icons };
        (Ui { reel: Default::default(),media: [0;2], media_changed: false, inspect_zoom: 0.0, inspect_anchor: Vec2::ZERO, scope_step: 0.0, raises: Default::default(), refused: false, chat: Default::default(), lobby: Default::default(), build: String::new(), note: None, show_file: None, learn: Default::default(), font, sheet, keys: Keys::default(), moments: false, recolour: vec![], bars: 0..0, minimap_rotate: false, minimap_range: 150.0, outfit: 0, outfit_names: vec![], outfit_t: 9.0, outfit_d: 0, scope_drop: 11.0 / (2.0 * 260.0 * 260.0), new_items: true, key_hints: true, safe: None, pois: vec![], prev: Screen::Menu, screen_t: 0.0, ptr: Ptr::default(), hot: HashMap::new(), hovered: 0, held: 0,
            an: Anim::default(), map_c: Vec2::ZERO, map_z: 1.0, map_zt: 1.0, map_drag: None, wheel: 0.0, drag_slot: None, contours: screens::contours(), tk: Default::default(), fi: Default::default(), wh: Default::default(), cockpit: Default::default(), ew: Default::default(), en: Default::default(), en_tag: 0.0, open: 1.0, ghost: false, leaving: None, still: false, navq: vec![], foc: vec![], foc_new: vec![], focus: 0, foc_vis: false, foc_r: None, foc_k: 0.0, primary: 0, fire: 0, adj: 0, load: Default::default(), rose_k: 1.0, mates: Default::default(), dn: Default::default(), glass: Default::default(), sway: Default::default(), carry: None, map_cur: None, map_me: Vec2::ZERO, map_kk: 1.0, map_half: Vec2::ONE, last_size: Vec2::ZERO, last_mouse: Vec2::ZERO, help: 0 }, tex)
    }
    /// True once after the player pressed something that cannot be done now: a locked mode, a button that waits.
    pub fn take_refused(&mut self) -> bool { std::mem::take(&mut self.refused) }
    /// Labels for the maps.
    pub fn set_pois(&mut self, p: &[Poi]) { self.pois = p.iter().map(|p| (p.name.clone(), p.pos, p.named)).collect() }
    /// Wheel delta in notches (positive = zoom in). Only the full map uses it.
    pub fn scroll(&mut self, d: f32) { self.wheel += d }
    /// Keyboard step for the open screen; ignored while playing. The focus ring appears with the first key and hides when the mouse moves.
    pub fn nav(&mut self, n: Nav) { if self.navq.len() < 16 { self.navq.push(n) } }
    /// Insets in pixels: left, top, right, bottom (NSScreen.safeAreaInsets * scale). Without this a full-screen notch display is recognised by its aspect ratio.
    pub fn set_safe_area(&mut self, i: Option<[f32; 4]>) { self.safe = i }
    /// Pixels per design unit for a given window.
    pub fn unit(size: Vec2, scale: f32) -> f32 { let sc = if scale > 0.0 { scale } else { 1.0 }; let pt = size / sc; (pt.y / 832.0).min(pt.x / 1280.0).clamp(0.72, 3.0) * sc }

    pub fn frame(&mut self, h: &HudState, out: &mut UiDrawList) -> Vec<UiAction> {
        out.verts.clear(); out.cmds.clear(); self.bars = 0..0; if !(h.size.x >= 16.0 && h.size.y >= 16.0) { return vec![] }
        let u = Self::unit(h.size, h.scale) * if h.settings.ui_scale.is_finite() { h.settings.ui_scale.clamp(0.8, 1.3) } else { 1.0 }; let (w, hh) = (h.size.x / u, h.size.y / u); let dt = if h.dt.is_finite() { h.dt.clamp(0.0, 0.1) } else { 0.0 };
        let sa = self.safe.map(|s| s.map(|v| v / u)).unwrap_or_else(|| { let a = h.size.x / h.size.y; [0.0, if (1.535..1.552).contains(&a) && h.size.y >= 1600.0 { 32.0 } else { 0.0 }, 0.0, 0.0] });
        self.still = h.settings.reduced_motion; let was = self.ptr.down; self.ptr = Ptr { p: h.mouse / u, down: h.mouse_down, press: h.mouse_clicked || (h.mouse_down && !was), release: (!h.mouse_down && was) || (h.mouse_clicked && !h.mouse_down) };
        if h.screen != self.prev { let from = self.prev; self.prev = h.screen; self.screen_t = 0.0; self.hot.clear(); self.held = 0; self.drag_slot = None; self.map_drag = None; self.carry = None; self.map_cur = None; self.foc.clear(); self.focus = 0; self.primary = 0; self.foc_r = None; self.foc_vis = false; self.navq.clear();
            // overlays fade out over whatever follows them
            self.leaving = (matches!(from, Screen::Map | Screen::Inventory | Screen::Paused | Screen::Settings) && matches!(h.screen, Screen::Playing | Screen::Menu | Screen::Paused)).then_some((from, 0.0));
            if h.screen == Screen::Playing && matches!(from, Screen::Menu | Screen::Loading | Screen::Defeat | Screen::Victory) { self.an = Anim::default() }
            if h.screen == Screen::Map { self.open_map(h) } } else { self.screen_t += dt }
        if h.size != self.last_size { self.last_size = h.size; self.foc_r = None; self.map_drag = None } if (h.mouse - self.last_mouse).length() > 2.0 { self.last_mouse = h.mouse; if self.navq.is_empty() { self.foc_vis = false; self.map_cur = None } }
        let mut act0 = vec![]; self.fire = 0; self.adj = 0; if h.screen == Screen::Playing { self.navq.clear() } if !self.navq.is_empty() { let n = self.navq.remove(0); self.step_focus(n, &mut act0) }
        let (font, sheet) = (std::mem::replace(&mut self.font, font::Font { faces: vec![], w: 1, h: 1, disp: Default::default() }), std::mem::take(&mut self.sheet));
        let mut cx = Cx { h, p: Painter::new(out, &font, &sheet, u), w, hh, s: sa, act: act0, dt }; cx.p.sheet2 = self.new_items; let hov = self.hovered; self.hovered = 0; self.foc_new.clear();
        self.track(&mut cx); self.track_team(&cx); self.dn.tick(h, dt); self.open = ease(self.screen_t / SLOW); self.ghost = false; if !matches!(self.reel,ReelOverlay::Library(_)|ReelOverlay::Player(_)){ self.draw_screen(&mut cx, h.screen); }
        if let Some((s, t)) = self.leaving { let k = 1.0 - ease(t / 0.11); if k <= 0.01 { self.leaving = None } else { self.leaving = Some((s, t + dt)); self.ghost = true; self.open = k; let (st, n) = (std::mem::replace(&mut self.screen_t, 60.0), cx.act.len()); let ptr = std::mem::replace(&mut self.ptr, Ptr { p: Vec2::splat(-1e4), ..Default::default() }); let a = cx.p.alpha; cx.p.alpha = k; match s { Screen::Map => self.full_map(&mut cx), Screen::Inventory => self.inventory(&mut cx), Screen::Settings => self.settings(&mut cx), _ => self.paused(&mut cx) } cx.p.alpha = a; cx.act.truncate(n); self.ptr = ptr; self.screen_t = st; self.ghost = false } }
        std::mem::swap(&mut self.foc, &mut self.foc_new); self.focus_ring(&mut cx); self.emote_wheel(&mut cx);
        if h.show_perf || h.settings.show_fps { self.perf(&mut cx) }
        if self.hovered != 0 && self.hovered != hov { cx.act.push(UiAction::Hover) } if self.ptr.release { self.held = 0 } self.wheel = 0.0;
        self.draw_reels(&mut cx);
        let act = cx.act; drop(cx.p); if !self.recolour.is_empty() { for (i, v) in out.verts.iter_mut().enumerate() { let t = if self.bars.contains(&i) { &self.recolour[..self.recolour.len().min(3)] } else { &self.recolour[..] }; let n = options::recoloured([v.color[0], v.color[1], v.color[2]], t); v.color[..3].copy_from_slice(&n) } } self.font = font; self.sheet = sheet; act
    }
    fn draw_screen(&mut self, cx: &mut Cx, s: Screen) {
        if s == Screen::Menu && self.note.is_some() && !self.ghost { self.ghost = true; self.draw_under(cx, s); self.ghost = false; self.menu_note(cx) } else { self.draw_under(cx, s) }
    }
    fn draw_under(&mut self, cx: &mut Cx, s: Screen) {
        match s {
            Screen::Menu if cx.h.lobby.on => self.lobby(cx),
            Screen::Menu => { self.menu(cx); self.social(cx); self.chat(cx, 1.0); if !self.build.is_empty() { let preview = self.build.starts_with("Preview"); cx.p.text(T::label(if preview { 22.0 } else { 14.0 }).col(if preview { pal::CORAL } else { pal::DIM }).world(), 72.0, cx.hh - 36.0, &self.build); } }
            Screen::Settings => self.settings(cx), Screen::Loading => self.loading(cx), Screen::Playing => self.hud(cx), Screen::Paused => self.paused(cx),
            Screen::Map => self.full_map(cx), Screen::Inventory => { self.hud(cx); self.inventory(cx) } Screen::Defeat => self.recap(cx, false), Screen::Victory => self.recap(cx, true) }
    }
    /// Move the focus (or act on it) from last frame's controls.
    fn step_focus(&mut self, n: Nav, act: &mut Vec<UiAction>) {
        let arrows = matches!(n, Nav::Up | Nav::Down | Nav::Left | Nav::Right);
        if self.prev == Screen::Map && (arrows || n == Nav::Accept && !self.foc_vis) { self.foc_vis = false; self.map_key(n, act); return }
        if self.foc.is_empty() { return } let at = self.foc.iter().position(|f| f.0 == self.focus); let first = self.foc.iter().position(|f| f.0 == self.primary).unwrap_or(0);
        if n == Nav::Accept { let i = at.unwrap_or(first); let id = self.foc[i].0; if self.foc_vis || id == self.primary { self.fire = id } self.focus = id; self.foc_vis = true; return }
        let Some(i) = at.filter(|_| self.foc_vis) else { let i = at.unwrap_or(first); self.focus = self.foc[i].0; self.foc_vis = true; act.push(UiAction::Hover); return };
        let len = self.foc.len(); let (_, q, adj) = self.foc[i]; if adj && matches!(n, Nav::Left | Nav::Right) { self.adj = if n == Nav::Left { -1 } else { 1 }; return }
        let j = match n { Nav::Next => (i + 1) % len, Nav::Prev => (i + len - 1) % len, _ => { let d = match n { Nav::Up => vec2(0., -1.), Nav::Down => vec2(0., 1.), Nav::Left => vec2(-1., 0.), _ => vec2(1., 0.) };
            // nearest control that way, sideways distance counts more; past the end, up and down wrap round
            let cost = |o: &R, far: f32| { let v = o.c() - q.c(); let along = v.dot(d); let gap = if d.x == 0.0 { (o.x - q.r()).max(q.x - o.r()).max(0.0) } else { (o.y - q.b()).max(q.y - o.b()).max(0.0) }; let side = v.perp_dot(d).abs(); along * far + gap * 4.0 + side * 0.4 };
            let best = |want: bool| self.foc.iter().enumerate().filter(|(k, f)| *k != i && if want { (f.1.c() - q.c()).dot(d) > 3.0 && (d.x == 0.0 || lobby::beside((self.focus, q), (f.0, f.1))) } else { d.x == 0.0 && (f.1.c() - q.c()).dot(d) < -3.0 }).min_by(|a, b| cost(&a.1.1, 1.0).total_cmp(&cost(&b.1.1, 1.0))).map(|x| x.0); best(true).or_else(|| best(false)).unwrap_or(i) } };
        if j != i { self.focus = self.foc[j].0; act.push(UiAction::Hover) }
    }
    /// One amber ring that travels between controls.
    fn focus_ring(&mut self, cx: &mut Cx) {
        let q = self.foc.iter().find(|f| f.0 == self.focus).map(|f| f.1); step(&mut self.foc_k, self.foc_vis && q.is_some(), FAST, cx.dt); let Some(q) = q else { self.foc_r = None; return };
        let mut c = self.foc_r.unwrap_or(q); if self.still || self.foc_k < 0.2 { c = q } let s = 0.10; glide(&mut c.x, q.x, s, cx.dt); glide(&mut c.y, q.y, s, cx.dt); glide(&mut c.w, q.w, s, cx.dt); glide(&mut c.h, q.h, s, cx.dt); self.foc_r = Some(c); let k = ease(self.foc_k); if k < 0.01 { return }
        let o = c.grow(4.0); let cut = (o.h * 0.26).min(22.0); cx.p.shape(o.grow(1.5), Bx { rad: 2.0, cut, border: 5.0, top: fade(pal::DEEP, 0.55 * k), bot: fade(pal::DEEP, 0.55 * k), ..Bx::S }); cx.p.shape(o, Bx { rad: 1.5, cut, border: 2.0, top: fade(pal::AMBER, k), bot: fade(pal::AMBER, k), ..Bx::S });
    }
    /// Hover, press and focus behaviour for a rectangle. Returns (highlight 0..1, activated by mouse or key).
    pub(crate) fn hit(&mut self, cx: &mut Cx, id: u32, q: R) -> (f32, bool) { self.hit_adj(cx, id, q, false) }
    pub(crate) fn hit_adj(&mut self, cx: &mut Cx, id: u32, q: R, adj: bool) -> (f32, bool) {
        if self.ghost { return (0.0, false) } self.foc_new.push((id, q, adj)); let over = q.has(self.ptr.p) && (self.held == 0 || self.held == id); if over { self.hovered = id; self.help = id; if self.ptr.press { self.held = id; self.focus = id } }
        let foc = self.foc_vis && self.focus == id; if foc { self.help = id } let key = self.fire == id && id != 0; let clicked = over && self.ptr.release && self.held == id || key; if clicked { cx.act.push(UiAction::Click) }
        let down = self.held == id && self.ptr.down && over; let t = self.hot.entry(id).or_insert([0.0; 3]); step(&mut t[0], over || foc, BASE, cx.dt); if key { t[1] = 1.0 } else { step(&mut t[1], down, FAST, cx.dt) } (ease(t[0]), clicked)
    }
    /// How far a control is pressed in, 0..1.
    pub(crate) fn pressed(&self, id: u32) -> f32 { self.hot.get(&id).map_or(0.0, |t| ease(t[1])) }
    /// Slow heartbeat for alarms, steady with reduced motion.
    pub(crate) fn pulse(&self, t: f32, hz: f32) -> f32 { if self.still { 0.5 } else { 0.5 + 0.5 * (t * hz * std::f32::consts::TAU).sin() } }
    /// Display name of an item: the sim's, else the variant split into words.
    /// The one name of a thing on every screen: from the simulation when the app fills it, else the same list here.
    pub(crate) fn name(h: &HudState, k: ItemKind) -> String { h.item_names.get(k as usize).filter(|n| !n.is_empty()).map_or_else(|| screens::item_name(k).to_string(), |n| n.to_string()) }
}
