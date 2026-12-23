//! Shared paint. Four invented makers (docs/ART_BIBLE.md section 7); told apart by silhouette first, colour second:
//! * SKERROW INSTRUMENT CO. - ivory enamel, ink polymer, brass dials, sight bar on two posts: AR, pistol, sniper.
//! * BRACK & DAUGHTERS     - fat tube over a boat-hull timber fore-end, teal steel, big rivets: pump, tac.
//! * LUMBRY ELECTRIC       - plum bakelite, zinc coil fins, ribbed cable, amber window: SMG, charge cells.
//! * HAGSTANE WORKS        - mustard castings, charcoal, hex nuts, hoop handles, hose clamps: launcher, grenade, pickaxe.
use crate::tk::{pt, Pt};
use pal_core::Mat;
pub const STEEL: Pt = pt(Mat::GunMetal, 0x5B646E, 0.42);
pub const STEEL_DK: Pt = pt(Mat::GunMetal, 0x3A424C, 0.36);
pub const STEEL_LT: Pt = pt(Mat::MetalBare, 0xA9B2B8, 0.4);
pub const BRASS: Pt = pt(Mat::MetalBare, 0xD9A64A, 0.4);
pub const VOID: Pt = pt(Mat::GunPolymer, 0x15191E, 0.0);
pub const RUBBER: Pt = pt(Mat::Rubber, 0x2B3037, 0.16);
pub const CHAR: Pt = pt(Mat::GunPolymer, 0x343B45, 0.24);
pub const TEAL: Pt = pt(Mat::GunPolymer, 0x2C7F86, 0.28);
pub const TEAL_DK: Pt = pt(Mat::GunPolymer, 0x1E565F, 0.26);
pub const SAND: Pt = pt(Mat::GunPolymer, 0xD8BC8C, 0.3);
pub const MUSTARD: Pt = pt(Mat::MetalPainted, 0xE0A22E, 0.4);
pub const WOOD: Pt = pt(Mat::WoodPainted, 0x9A5B31, 0.26);
pub const CHALK: Pt = pt(Mat::GunPolymer, 0xE6E1D3, 0.5);
pub const CORAL: Pt = pt(Mat::GunPolymer, 0xF0684A, 0.3);
pub const ORANGE: Pt = pt(Mat::MetalPainted, 0xE4722B, 0.36);
pub const SLATE: Pt = pt(Mat::MetalPainted, 0x5A6C7C, 0.34);
/// Rarity accent: near-white, multiplied by the instance tint.
pub const ACCENT: Pt = pt(Mat::GunPolymer, 0xF2EFE8, 0.4).tint();
pub const AMBER: Pt = pt(Mat::Emissive, 0xFFB03A, 0.0).glow(110);
pub const CYAN: Pt = pt(Mat::Emissive, 0x35D6E8, 0.0).glow(70);
pub const LENS: Pt = pt(Mat::Plastic, 0x1F5F78, 0.0);

// --- art-bible paints (weapons)
pub const IVORY: Pt = pt(Mat::MetalPainted, 0xEFE4CB, 0.55);
pub const IVORY_DK: Pt = pt(Mat::MetalPainted, 0xCDBE9F, 0.4);
pub const INK: Pt = pt(Mat::GunPolymer, 0x26345A, 0.26);
pub const INK_DK: Pt = pt(Mat::GunPolymer, 0x1C2746, 0.22);
/// Raised ribs and grip texture on ink parts.
pub const INK_LT: Pt = pt(Mat::GunPolymer, 0x35467A, 0.26);
pub const DIAL: Pt = pt(Mat::MetalBare, 0xE0A545, 0.45);
pub const TIMBER: Pt = pt(Mat::WoodPainted, 0x9C6640, 0.3);
pub const TIMBER_DK: Pt = pt(Mat::WoodPainted, 0x7E4A2B, 0.24);
pub const TEAL_ST: Pt = pt(Mat::MetalPainted, 0x2B9A98, 0.34);
pub const TEAL_LO: Pt = pt(Mat::MetalPainted, 0x1B6C75, 0.3);
pub const PLUM: Pt = pt(Mat::Plastic, 0x6E3B55, 0.24);
pub const PLUM_DK: Pt = pt(Mat::Plastic, 0x4C2A40, 0.2);
pub const ZINC: Pt = pt(Mat::MetalBare, 0x9DAAB1, 0.4);
pub const CAST: Pt = pt(Mat::MetalPainted, 0xD8A038, 0.4);
pub const CAST_DK: Pt = pt(Mat::MetalPainted, 0xA87622, 0.34);
pub const COAL: Pt = pt(Mat::GunPolymer, 0x3A3B48, 0.24);
/// Dark blued steel: barrels, magazines, muzzles (L* 25-35).
pub const BLUED: Pt = pt(Mat::GunMetal, 0x363E4A, 0.3);
/// Pressed cork: grips and cheek panels of the instrument makers.
pub const CORK: Pt = pt(Mat::Leather, 0xAE7D50, 0.16);
/// Waxed canvas wrap with stitching, saddle leather, oiled walnut: hand surfaces of the Skerrow sidearm and long rifle.
pub const CANVAS: Pt = pt(Mat::Fabric, 0xB7A077, 0.1);
pub const LEATHER: Pt = pt(Mat::Leather, 0x74482F, 0.2);
pub const WALNUT: Pt = pt(Mat::WoodPainted, 0x6A3F28, 0.24);
/// Ranging band (Skerrow only), unequal lengths 3:1:1.
pub const BAND: [Pt; 3] = [pt(Mat::MetalPainted, 0xEE6345, 0.34), pt(Mat::MetalPainted, 0xF1E6CE, 0.4), pt(Mat::MetalPainted, 0x26345A, 0.24)];
/// Rarity tag enamel: near-white, multiplied by the instance tint.
pub const TAG: Pt = pt(Mat::Plastic, 0xF6F3EC, 0.3).tint();
