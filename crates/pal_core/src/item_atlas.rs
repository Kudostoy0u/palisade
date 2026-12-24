//! Where every picture lives in the `UiTex::Items` sheet. Shared by the painter of the sheet (pal_app::item_icons) and its reader (pal_ui).
//! 3072 wide, 8 columns of 384 (the largest use on screen is 316 px at 2560 x 1664). Rows: portraits, build pieces and packs (256), feed profiles (256 x 128),
//! small outlined pictures (128). Every other place is derived from ITEM_KINDS, so new kinds only make the sheet higher.
//! Portraits sit at column kind % 8, row kind / 8, so `cell(kind) / (8, rows())` stays true. Everything has a transparent ground.
use crate::{game::*, PieceKind};
pub const CELL: u32 = 384; pub const COLS: u32 = 8; pub const WIDTH: u32 = CELL * COLS;
const PR: u32 = (ITEM_KINDS as u32).div_ceil(COLS);
const Y_BUILD: u32 = PR * CELL; const Y_FEED: u32 = Y_BUILD + 2 * 256; const WIDE: u32 = WIDTH / 256; const FEED_ROWS: u32 = (ITEM_KINDS as u32).div_ceil(WIDE); const Y_SMALL: u32 = Y_FEED + FEED_ROWS * 128;
/// Rows of `CELL` in the whole sheet; the height is a multiple of `CELL`.
pub const ROWS: u32 = (Y_SMALL + (ITEM_KINDS as u32 + MARKS as u32).div_ceil(2 * WIDE) * 128).div_ceil(CELL);
pub const HEIGHT: u32 = ROWS * CELL;
/// Backdrops are painted past their edge by this many pixels so mips never bleed; `backdrop()` already insets.
pub const GUTTER: u32 = 16;

/// Full-tile slot backgrounds. The first five follow `Rarity`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)]
pub enum Backdrop { Common, Uncommon, Rare, Epic, Legendary, /// pickaxe and other permanent tools
    Tool, /// an empty slot
    Empty, /// items without a rarity: ammunition, materials, build plan
    Plain }
impl Backdrop { pub fn of(item: Option<ItemKind>, r: Option<Rarity>) -> Backdrop { use Backdrop::*; match (item, r) { (None, _) => Empty, (Some(ItemKind::Pickaxe), _) => Tool, (_, Some(r)) => [Common, Uncommon, Rare, Epic, Legendary][r as usize], _ => Plain } } }
/// Things on the map and in the locker page that are not an `ItemKind`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)]
pub enum Mark { Locker, AmmoBox, SupplyCrate, Courier, Glider, PackA, PackB, PackC }
pub const MARKS: usize = 8;

/// x, y, w, h in sheet pixels.
pub type Cell = [u32; 4];
pub fn portrait(k: ItemKind) -> Cell { let i = k as u32; [i % COLS * CELL, i / COLS * CELL, CELL, CELL] }
/// No longer in the sheet: the HUD draws its own fields (pal_ui rack.rs). Kept for old callers, who get one transparent pixel.
pub fn backdrop(_: Backdrop) -> Cell { [0, 0, 1, 1] }
/// A build piece in one of the three materials (0 timber, 1 clay, 2 steel).
pub fn piece(k: PieceKind, res: usize) -> Cell { big(k as u32 * 3 + res.min(2) as u32) }
/// Glider and packs as 256 px portraits (the first four marks have only the small picture).
pub fn pack(m: Mark) -> Option<Cell> { (m as u32).checked_sub(4).map(|i| big(12 + i)) }
fn big(i: u32) -> Cell { [i % WIDE * 256, Y_BUILD + i / WIDE * 256, 256, 256] }
/// Side profile, 2:1, muzzle to the right, inked outline: elimination feed and other one-line places.
pub fn feed(k: ItemKind) -> Cell { let i = k as u32; [i % WIDE * 256, Y_FEED + i / WIDE * 128, 256, 128] }
/// 128 px, inked outline, made for 20-48 px: counters, prompts, map.
pub fn small(k: ItemKind) -> Cell { sm(k as u32) }
pub fn mark(m: Mark) -> Cell { sm(ITEM_KINDS as u32 + m as u32) }
fn sm(i: u32) -> Cell { [i % (2 * WIDE) * 128, Y_SMALL + i / (2 * WIDE) * 128, 128, 128] }
/// u0, v0, u1, v1.
pub fn uv(c: Cell) -> [f32; 4] { let (w, h) = (WIDTH as f32, HEIGHT as f32); [c[0] as f32 / w, c[1] as f32 / h, (c[0] + c[2]) as f32 / w, (c[1] + c[3]) as f32 / h] }

#[cfg(test)] mod tests { use super::*;
    #[test] fn cells_do_not_overlap() {
        let mut v: Vec<Cell> = ItemKind::ALL.iter().flat_map(|k| [portrait(*k), feed(*k), small(*k)]).collect(); use Mark::*; v.extend([Locker, AmmoBox, SupplyCrate, Courier, Glider, PackA, PackB, PackC].iter().flat_map(|m| [Some(mark(*m)), pack(*m)]).flatten());
        for k in [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid] { for r in 0..3 { v.push(piece(k, r)) } }
        for (i, a) in v.iter().enumerate() { assert!(a[0] + a[2] <= WIDTH && a[1] + a[3] <= HEIGHT, "{a:?}"); for b in &v[..i] { assert!(a[0] >= b[0] + b[2] || b[0] >= a[0] + a[2] || a[1] >= b[1] + b[3] || b[1] >= a[1] + a[3], "{a:?} {b:?}") } }
    }
}
