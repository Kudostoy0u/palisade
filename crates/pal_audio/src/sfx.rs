//! Every sound effect: a table of playback properties plus one small synthesis recipe each.
//! Recipes layer transient / body / noise / mechanical parts; the bank matches loudness afterwards.
use crate::dsp::*;
use pal_core::math::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Bus { World, Ambience, Cue }
pub struct Def {
    pub name: &'static str, pub vars: u8,
    /// loudest 50 ms (400 ms for loops), K-weighted dB at gain 1
    pub loud: f32,
    /// full level inside `near` metres, silent beyond `far`
    pub near: f32, pub far: f32,
    /// 0..255, stealing order
    pub prio: u8, pub send: f32, /// random playback-rate spread (+-)
    pub jit: f32, /// how strongly it ducks music / ambience
    pub duck: f32, pub cap: u8, pub bus: Bus, pub looped: bool,
    pub gen: fn(&mut Rng, usize) -> S,
}
macro_rules! sfx {
    ($($n:ident: $v:expr, $l:expr, $near:expr, $far:expr, $p:expr, $s:expr, $j:expr, $d:expr, $c:expr, $b:ident, $lp:expr, $g:expr;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)] #[repr(u16)] pub enum Sfx { $($n),* }
        /// Rows that are whole tunes of the car radio; rendered last.
        impl Sfx { pub fn radio(self) -> bool { matches!(self, Sfx::RadioShoals | Sfx::RadioNight | Sfx::RadioSalvage) } }
        impl Sfx { pub const ALL: &'static [Sfx] = &[$(Sfx::$n),*]; pub fn def(self) -> &'static Def { &DEFS[self as usize] } }
        pub static DEFS: &[Def] = &[$(Def { name: stringify!($n), vars: $v, loud: $l, near: $near, far: $far, prio: $p, send: $s, jit: $j, duck: $d, cap: $c, bus: Bus::$b, looped: $lp, gen: $g }),*];
    };
}
sfx! {
// name       vars loud  near far  prio send jit  duck cap bus loop recipe
ShotAr:         5, -13.0, 7.0, 220.0, 200, 0.16, 0.015, 0.7, 8, World, false, |r, _| guns::blast(r, &guns::M4);
ShotPump:       4, -9.5,  8.0, 240.0, 210, 0.22, 0.012, 1.0, 5, World, false, |r, _| guns::blast(r, &guns::PUMP);
ShotTac:        4, -11.0, 8.0, 220.0, 205, 0.20, 0.015, 0.9, 6, World, false, |r, _| guns::blast(r, &guns::SEMI12);
ShotSmg:        6, -14.5, 6.0, 190.0, 195, 0.14, 0.018, 0.6, 8, World, false, |r, _| guns::blast(r, &guns::UZI);
ShotPistol:     5, -13.0, 6.0, 190.0, 195, 0.16, 0.015, 0.6, 6, World, false, |r, _| guns::blast(r, &guns::PISTOL);
ShotSniper:     4, -9.0,  10.0, 320.0, 215, 0.26, 0.010, 1.0, 4, World, false, |r, _| guns::blast(r, &guns::BOLT308);
ShotLauncher:   4, -9.0, 8.0, 260.0, 215, 0.22, 0.030, 1.0, 4, World, false, |r, _| guns::rocket(r);
TailLight:      4, -28.5, 14.0, 300.0, 90, 0.10, 0.03, 0.2, 5, World, false, |r, _| tail(r, 0.50, 2900.0, 0.050, 0.15);
TailPistol:     4, -26.0, 14.0, 300.0, 90, 0.10, 0.03, 0.2, 4, World, false, |r, _| tail(r, 0.75, 1900.0, 0.092, 0.35);
TailRifle:      4, -22.0, 18.0, 380.0, 95, 0.10, 0.03, 0.3, 5, World, false, |r, _| tail(r, 1.1, 2800.0, 0.155, 0.5);
TailShotgun:    4, -18.8, 18.0, 360.0, 96, 0.10, 0.03, 0.3, 4, World, false, |r, _| tail(r, 1.45, 900.0, 0.32, 1.4);
TailTac:        4, -21.5, 18.0, 340.0, 95, 0.10, 0.03, 0.3, 4, World, false, |r, _| tail(r, 0.95, 1300.0, 0.135, 0.9);
TailLauncher:   4, -20.5, 18.0, 340.0, 95, 0.10, 0.03, 0.3, 3, World, false, |r, _| tail(r, 1.45, 1100.0, 0.27, 1.4);
TailSniper:     4, -18.5, 26.0, 520.0, 100, 0.10, 0.02, 0.4, 3, World, false, |r, _| tail(r, 1.48, 1900.0, 0.27, 1.0);
FarLight:       4, -20.0, 45.0, 850.0, 150, 0.22, 0.03, 0.1, 6, World, false, |r, _| guns::away(r, 126.0, 1000.0, 0.020, 0.05);
FarPistol:      4, -19.5, 45.0, 850.0, 150, 0.26, 0.03, 0.1, 5, World, false, |r, _| guns::away(r, 156.0, 2400.0, 0.020, 0.26);
FarRifle:       4, -18.0, 55.0, 950.0, 155, 0.30, 0.03, 0.1, 7, World, false, |r, _| guns::cracked(r, 100.0, 2100.0, 0.034, 0.4, 0.55, 0.04);
FarShotgun:     4, -16.5, 55.0, 950.0, 155, 0.32, 0.03, 0.1, 5, World, false, |r, _| guns::away(r, 46.0, 480.0, 0.130, 0.9);
FarTac:         4, -17.5, 55.0, 950.0, 155, 0.28, 0.03, 0.1, 5, World, false, |r, _| guns::away(r, 80.0, 760.0, 0.056, 0.10);
FarLauncher:    4, -17.5, 55.0, 950.0, 155, 0.28, 0.03, 0.1, 4, World, false, |r, _| guns::away(r, 50.0, 1400.0, 0.11, 0.22);
FarSniper:      4, -16.0, 80.0, 1200.0, 160, 0.35, 0.02, 0.2, 4, World, false, |r, _| guns::cracked(r, 62.0, 1900.0, 0.07, 0.95, 0.9, 0.085);
BulletWhiz:     5, -19.0, 2.5, 30.0, 170, 0.05, 0.08, 0.0, 4, World, false, whiz;
Casing:         5, -34.0, 2.0, 14.0, 20, 0.15, 0.06, 0.0, 4, World, false, |r, _| guns::case(r, 3500.0, true);
ShellHull:      3, -34.0, 2.0, 14.0, 20, 0.15, 0.06, 0.0, 3, World, false, hull;
DryFire:        2, -25.0, 3.0, 25.0, 140, 0.08, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 1050.0);
PumpRack:       4, -21.0, 4.0, 45.0, 150, 0.12, 0.02, 0.0, 3, World, false, |r, _| guns::pump(r);
BoltCycle:      4, -21.5, 4.0, 45.0, 150, 0.12, 0.02, 0.0, 2, World, false, |r, _| guns::turn_bolt(r);
MagOutLight:    2, -25.0, 3.0, 32.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 1500.0);
MagOutRifle:    2, -24.0, 3.0, 36.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 1050.0);
MagOutHeavy:    2, -23.0, 3.0, 40.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 760.0);
MagInLight:     2, -23.5, 3.0, 32.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 1500.0);
MagInRifle:     2, -22.5, 3.0, 36.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 1050.0);
MagInHeavy:     2, -21.5, 3.0, 40.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 760.0);
ChargeLight:    2, -24.0, 3.0, 32.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 1500.0);
ChargeRifle:    2, -23.0, 3.0, 36.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 1050.0);
ChargeHeavy:    2, -22.0, 3.0, 40.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 760.0);
ShellInsert:    5, -24.0, 3.0, 34.0, 130, 0.10, 0.03, 0.0, 3, World, false, |r, _| guns::shell(r);
SwapGun:        3, -27.0, 2.5, 22.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| guns::draw(r, 1000.0, 0.28);
SwapSoft:       3, -29.0, 2.5, 16.0, 80, 0.06, 0.04, 0.0, 3, World, false, |r, _| swap_soft(r);
DrawLight:      3, -28.0, 2.5, 20.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| guns::draw(r, 1350.0, 0.16);
DrawShot:       3, -26.0, 2.5, 24.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| guns::draw(r, 760.0, 0.34);
DrawHeavy:      3, -26.0, 2.5, 24.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| guns::draw(r, 680.0, 0.40);
DrawPick:       3, -28.0, 2.5, 20.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| draw(r, 1.0, 0.16, 2);
DrawPlan:       3, -28.0, 2.5, 16.0, 90, 0.05, 0.04, 0.0, 3, World, false, |r, _| draw_plan(r);
Rustle:         4, -35.0, 2.5, 12.0, 30, 0.02, 0.06, 0.0, 1, World, false, |r, _| rustle_turn(r);
Swing:          5, -25.0, 3.0, 26.0, 110, 0.05, 0.05, 0.0, 4, World, false, |r, _| swing(r);
Throw:          3, -24.0, 3.0, 26.0, 110, 0.05, 0.05, 0.0, 3, World, false, |r, _| throw(r);
ImpactDirt:     5, -23.0, 4.0, 60.0, 70, 0.08, 0.10, 0.0, 6, World, false, |r, _| imp_soft(r, 150.0, 1700.0, 14);
ImpactSand:     4, -24.0, 4.0, 50.0, 70, 0.06, 0.10, 0.0, 5, World, false, |r, _| imp_soft(r, 110.0, 4200.0, 40);
ImpactSnow:     4, -25.0, 4.0, 45.0, 70, 0.05, 0.10, 0.0, 5, World, false, imp_snow;
ImpactRock:     5, -21.0, 5.0, 80.0, 75, 0.14, 0.08, 0.0, 6, World, false, |r, _| imp_stone(r, 1.0, 0.35);
ImpactBrick:    4, -21.0, 5.0, 75.0, 75, 0.12, 0.08, 0.0, 6, World, false, |r, _| imp_stone(r, 0.66, 0.7);
ImpactWood:     5, -21.0, 5.0, 75.0, 75, 0.10, 0.08, 0.0, 6, World, false, |r, _| imp_wood(r);
ImpactMetal:    5, -20.5, 5.0, 100.0, 78, 0.16, 0.08, 0.0, 6, World, false, |r, _| imp_metal(r);
ImpactGlass:    4, -20.5, 5.0, 80.0, 78, 0.14, 0.06, 0.0, 4, World, false, |r, _| glass(r, 0.5, 14);
ImpactLeaf:     4, -26.0, 4.0, 35.0, 55, 0.04, 0.10, 0.0, 4, World, false, |r, _| rustle(r, 0.24, 10);
ImpactFabric:   3, -25.0, 4.0, 35.0, 55, 0.04, 0.10, 0.0, 3, World, false, imp_fabric;
ImpactWater:    4, -22.0, 5.0, 60.0, 70, 0.10, 0.10, 0.0, 4, World, false, |r, _| splash(r, 0.45, 1.0);
ImpactFlesh:    4, -21.5, 5.0, 55.0, 100, 0.06, 0.06, 0.0, 4, World, false, imp_flesh;
ImpactShield:   4, -21.5, 5.0, 65.0, 100, 0.10, 0.05, 0.0, 4, World, false, imp_shield;
HarvestWood:    5, -17.0, 4.5, 60.0, 135, 0.10, 0.03, 0.1, 4, World, false, |r, _| harvest_wood(r);
HarvestStone:   5, -17.0, 4.5, 65.0, 135, 0.12, 0.03, 0.1, 4, World, false, |r, _| harvest_stone(r);
HarvestMetal:   5, -17.5, 4.5, 75.0, 135, 0.14, 0.03, 0.1, 4, World, false, |r, _| harvest_metal(r);
WeakWood:       2, -19.5, 5.0, 40.0, 145, 0.18, 0.0, 0.1, 3, Cue, false, |_, _| weak(&[(1.0, 1.0, 0.13), (3.98, 0.42, 0.045), (9.1, 0.12, 0.018)], 0.35);
WeakStone:      2, -20.0, 5.0, 40.0, 145, 0.18, 0.0, 0.1, 3, Cue, false, |_, _| weak(&[(1.0, 1.0, 0.17), (2.76, 0.4, 0.07), (5.4, 0.22, 0.03)], 0.5);
WeakMetal:      2, -20.0, 5.0, 40.0, 145, 0.20, 0.0, 0.1, 3, Cue, false, |_, _| weak(&[(1.0, 1.0, 0.3), (2.0, 0.5, 0.2), (3.01, 0.35, 0.12), (5.43, 0.2, 0.06)], 0.7);
BreakTree:      4, -15.5, 8.0, 110.0, 140, 0.16, 0.05, 0.3, 3, World, false, |r, _| break_tree(r);
BreakWood:      4, -15.5, 7.0, 110.0, 125, 0.14, 0.06, 0.2, 5, World, false, |r, _| break_wood(r);
BreakStone:     4, -15.0, 7.0, 120.0, 125, 0.16, 0.06, 0.2, 5, World, false, |r, _| break_stone(r);
BreakMetal:     4, -15.5, 7.0, 130.0, 125, 0.18, 0.06, 0.2, 5, World, false, |r, _| break_metal(r);
BreakGlass:     4, -17.0, 7.0, 100.0, 120, 0.16, 0.05, 0.1, 3, World, false, |r, _| glass(r, 1.1, 46);
PlaceWood:      5, -19.0, 3.4, 70.0, 140, 0.10, 0.03, 0.0, 5, World, false, |r, _| place_wood(r);
PlaceBrick:     5, -19.0, 3.4, 70.0, 140, 0.12, 0.03, 0.0, 5, World, false, |r, _| place_brick(r);
PlaceMetal:     5, -19.5, 3.4, 75.0, 140, 0.14, 0.03, 0.0, 5, World, false, |r, _| place_metal(r);
EditStart:      4, -26.0, 3.0, 20.0, 150, 0.06, 0.0, 0.0, 2, Cue, false, |r, _| edit_start(r);
EditTick:       4, -28.0, 3.0, 12.0, 150, 0.03, 0.0, 0.0, 4, Cue, false, |r, _| edit_tick(r);
EditConfirm:    4, -22.0, 4.0, 40.0, 150, 0.10, 0.02, 0.0, 3, World, false, |r, _| edit_confirm(r);
BuildDenied:    4, -26.0, 3.0, 10.0, 150, 0.02, 0.0, 0.0, 1, Cue, false, |r, _| denied(r);
HitBody:        5, -20.0, 1.0, 9.0, 230, 0.0, 0.015, 0.0, 3, Cue, false, |r, _| hit_body(r);
HitHead:        4, -16.5, 1.0, 9.0, 235, 0.05, 0.01, 0.2, 2, Cue, false, |r, _| hit_head(r);
HitShield:      5, -20.0, 1.0, 9.0, 230, 0.03, 0.015, 0.0, 3, Cue, false, |r, _| hit_shield(r);
ShieldBroke:    4, -14.5, 1.0, 9.0, 240, 0.10, 0.0, 0.4, 2, Cue, false, |r, _| shield_break(r, 1.0);
ElimCue:        4, -14.5, 1.0, 9.0, 250, 0.20, 0.0, 0.9, 1, Cue, false, elim;
HurtFlesh:      4, -17.0, 1.0, 9.0, 235, 0.03, 0.05, 0.3, 3, Cue, false, hurt_flesh;
HurtShield:     4, -17.5, 1.0, 9.0, 235, 0.05, 0.04, 0.3, 3, Cue, false, hurt_shield;
ShieldLost:     4, -13.5, 1.0, 9.0, 245, 0.12, 0.0, 0.7, 1, Cue, false, |r, _| shield_break(r, 0.6);
SelfDown:       2, -14.0, 1.0, 9.0, 250, 0.25, 0.0, 1.0, 1, Cue, false, |r, _| self_down(r);
OtherDown:      4, -22.0, 8.0, 130.0, 150, 0.25, 0.04, 0.0, 3, World, false, |r, _| other_down(r);
StepGrass:      6, -14.4, 9.0, 75.0, 160, 0.04, 0.05, 0.0, 6, World, false, |r, _| step_grass(r);
StepDirt:       6, -16.8, 9.0, 75.0, 160, 0.05, 0.05, 0.0, 6, World, false, |r, _| step_dirt(r);
StepSand:       5, -16.8, 9.0, 75.0, 160, 0.04, 0.05, 0.0, 5, World, false, |r, _| step_grit(r, 0.8, 3400.0);
StepStone:      6, -15.0, 9.0, 75.0, 160, 0.12, 0.05, 0.0, 6, World, false, |r, _| step_stone(r);
StepSnow:       6, -16.6, 9.0, 75.0, 160, 0.03, 0.05, 0.0, 6, World, false, |r, _| step_snow(r);
StepWood:       6, -17.5, 9.0, 75.0, 162, 0.10, 0.05, 0.0, 6, World, false, |r, _| step_wood(r);
StepMetal:      6, -17.5, 9.0, 75.0, 162, 0.16, 0.05, 0.0, 6, World, false, |r, _| step_metal(r);
StepWater:      5, -17.5, 9.0, 75.0, 160, 0.06, 0.06, 0.0, 5, World, false, |r, _| splash(r, 0.32, 0.45);
JumpOff:        3, -26.0, 3.0, 26.0, 120, 0.04, 0.05, 0.0, 3, World, false, jump;
LandSoft:       4, -19.0, 6.0, 46.0, 155, 0.06, 0.05, 0.0, 4, World, false, |r, _| land(r, 0.0);
LandHard:       4, -16.5, 4.5, 55.0, 165, 0.10, 0.04, 0.2, 3, World, false, |r, _| land(r, 1.0);
PickCommon:     2, -24.0, 2.5, 16.0, 120, 0.08, 0.0, 0.0, 2, Cue, false, |r, _| pickup(r, 0);
PickUncommon:   2, -23.0, 2.5, 16.0, 122, 0.10, 0.0, 0.0, 2, Cue, false, |r, _| pickup(r, 1);
PickRare:       2, -22.0, 2.5, 16.0, 124, 0.14, 0.0, 0.0, 2, Cue, false, |r, _| pickup(r, 2);
PickEpic:       2, -21.0, 2.5, 16.0, 126, 0.18, 0.0, 0.1, 2, Cue, false, |r, _| pickup(r, 3);
PickLegendary:  2, -20.0, 2.5, 16.0, 128, 0.22, 0.0, 0.2, 2, Cue, false, |r, _| pickup(r, 4);
PickAmmo:       3, -26.0, 2.5, 14.0, 100, 0.05, 0.04, 0.0, 3, World, false, |r, _| pick_ammo(r);
PickRes:        3, -26.0, 2.5, 14.0, 100, 0.05, 0.04, 0.0, 3, World, false, |r, _| pick_res(r);
Dropped:        3, -25.0, 3.0, 22.0, 60, 0.08, 0.05, 0.0, 4, World, false, |r, _| dropped(r);
Latch15:        1, -16.0, 3.0, 30.0, 180, 0.1, 0.0, 0.0, 2, World, false, |_, _| recorded(include_bytes!("../media/lock.pcm"));
Jet15:          1, -15.0, 5.0, 65.0, 160, 0.1, 0.0, 0.0, 2, World, false, |_, _| recorded(include_bytes!("../media/jet.pcm"));
LockerOpen:     1, -14.5, 5.0, 45.0, 180, 0.18, 0.02, 0.3, 3, World, false, |r, _| locker_open(r);
RevealCommon:   1, -22.0, 5.0, 40.0, 182, 0.22, 0.0, 0.2, 2, World, false, |r, _| reveal(r, 0);
RevealUncommon: 1, -21.0, 5.0, 40.0, 182, 0.24, 0.0, 0.2, 2, World, false, |r, _| reveal(r, 1);
RevealRare:     1, -20.0, 5.0, 45.0, 183, 0.26, 0.0, 0.3, 2, World, false, |r, _| reveal(r, 2);
RevealEpic:     1, -19.0, 5.0, 50.0, 184, 0.28, 0.0, 0.4, 2, World, false, |r, _| reveal(r, 3);
RevealLegendary:1, -18.0, 5.0, 60.0, 185, 0.30, 0.0, 0.5, 2, World, false, |r, _| reveal(r, 4);
SupplyCall:     1, -19.0, 60.0, 900.0, 175, 0.3, 0.0, 0.2, 2, World, false, |r, _| supply_call(r);
SupplyThud:     2, -13.5, 14.0, 170.0, 178, 0.2, 0.02, 0.4, 2, World, false, |r, _| supply_thud(r);
SupplyBeep:     1, -23.0, 9.0, 130.0, 125, 0.25, 0.0, 0.0, 3, World, false, |_, _| beep();
Explosion:      4, -7.5, 12.0, 330.0, 245, 0.30, 0.03, 1.0, 5, World, false, |r, _| explosion(r);
ExplosionFar:   4, -14.0, 60.0, 850.0, 170, 0.30, 0.04, 0.3, 4, World, false, |r, _| explosion_far(r);
Debris:         3, -24.0, 9.0, 90.0, 70, 0.12, 0.05, 0.0, 3, World, false, |r, _| debris(r);
GrenadeBounce:  4, -19.0, 5.0, 48.0, 185, 0.10, 0.06, 0.0, 3, World, false, |r, _| nade_bounce(r);
GliderOpen:     2, -12.5, 5.0, 70.0, 170, 0.08, 0.03, 0.3, 4, World, false, |r, _| glider_open(r);
GliderClose:    2, -22.0, 4.0, 40.0, 130, 0.06, 0.03, 0.0, 3, World, false, |r, _| glider_close(r);
TransportHorn:  1, -14.0, 40.0, 700.0, 170, 0.35, 0.0, 0.3, 1, World, false, |r, _| horn(r);
HatchJump:      2, -18.0, 6.0, 80.0, 160, 0.06, 0.03, 0.4, 3, World, false, |r, _| hatch(r);
StormWarn:      1, -18.5, 1.0, 9.0, 240, 0.30, 0.0, 0.6, 1, Cue, false, |r, _| storm_warn(r);
StormMove:      1, -15.5, 1.0, 9.0, 240, 0.30, 0.0, 0.7, 1, Cue, false, |r, _| storm_move(r);
StormZap:       4, -20.0, 1.0, 9.0, 225, 0.12, 0.05, 0.1, 2, Cue, false, |r, _| storm_zap(r);
Thunder:        4, -17.0, 60.0, 900.0, 60, 0.35, 0.06, 0.1, 3, Ambience, false, |r, _| thunder(r);
ConsumeDoneHp:  1, -20.0, 3.0, 26.0, 190, 0.12, 0.0, 0.1, 2, Cue, false, |r, _| heal_done(r);
ConsumeDoneSh:  1, -19.5, 3.0, 26.0, 190, 0.14, 0.0, 0.1, 2, Cue, false, |r, _| shield_done(r);
UiClick:        2, -25.0, 1.0, 9.0, 255, 0.0, 0.0, 0.0, 2, Cue, false, |r, _| ui_click(r);
UiHover:        2, -35.0, 1.0, 9.0, 220, 0.0, 0.01, 0.0, 2, Cue, false, |r, _| ui_hover(r);
UiConfirm:      1, -22.0, 1.0, 9.0, 255, 0.10, 0.0, 0.2, 1, Cue, false, |r, _| ui_confirm(r);
UiBack:         2, -26.0, 1.0, 9.0, 255, 0.0, 0.0, 0.0, 1, Cue, false, |r, _| ui_back(r);
UiSlot:         3, -28.0, 1.0, 9.0, 240, 0.0, 0.01, 0.0, 2, Cue, false, |r, _| ui_slot(r);
UiToggle:       2, -29.0, 1.0, 9.0, 240, 0.0, 0.01, 0.0, 2, Cue, false, |r, _| ui_toggle(r);
UiMarker:       1, -24.0, 1.0, 9.0, 250, 0.06, 0.0, 0.0, 1, Cue, false, |r, _| ui_marker(r);
MapOpen:        2, -25.0, 1.0, 9.0, 250, 0.03, 0.0, 0.1, 1, Cue, false, |r, _| map_sheet(r, true);
MapClose:       2, -27.0, 1.0, 9.0, 250, 0.02, 0.0, 0.1, 1, Cue, false, |r, _| map_sheet(r, false);
BirdA:          6, -30.0, 9.0, 80.0, 20, 0.30, 0.05, 0.0, 3, Ambience, false, bird_a;
BirdB:          5, -31.0, 9.0, 80.0, 20, 0.30, 0.05, 0.0, 2, Ambience, false, bird_b;
BirdC:          4, -31.0, 9.0, 90.0, 20, 0.35, 0.05, 0.0, 2, Ambience, false, bird_c;
Gull:           4, -29.0, 14.0, 160.0, 20, 0.30, 0.05, 0.0, 2, Ambience, false, gull;
// ---- loops
LoopWind:       1, -20.0, 1.0, 9.0, 60, 0.0, 0.0, 0.0, 2, Ambience, true, |r, _| loop_wind(r);
LoopRush:       1, -19.5, 1.0, 9.0, 80, 0.0, 0.0, 0.0, 2, Ambience, true, |r, _| loop_rush(r);
LoopFlutter:    1, -18.0, 5.0, 60.0, 90, 0.0, 0.0, 0.0, 3, World, true, |r, _| loop_flutter(r);
LoopRotor:      1, -13.5, 16.0, 420.0, 150, 0.12, 0.0, 0.0, 2, World, true, |r, _| loop_rotor(r);
LoopSquall:     1, -15.0, 1.0, 9.0, 85, 0.05, 0.0, 0.0, 2, World, true, |r, _| loop_squall(r);
LoopStatic:     1, -22.0, 1.0, 9.0, 85, 0.05, 0.0, 0.0, 2, World, true, |r, _| loop_static(r);
LoopSea:        1, -22.0, 1.0, 9.0, 50, 0.0, 0.0, 0.0, 2, Ambience, true, |r, _| loop_sea(r);
LoopLeaves:     1, -25.0, 1.0, 9.0, 40, 0.0, 0.0, 0.0, 2, Ambience, true, |r, _| loop_leaves(r);
LoopInsects:    1, -30.0, 1.0, 9.0, 40, 0.0, 0.0, 0.0, 2, Ambience, true, |r, _| loop_insects(r);
LoopRoom:       1, -36.0, 1.0, 9.0, 40, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| loop_room(r);
LoopLocker:     1, -16.0, 4.5, 38.0, 120, 0.12, 0.0, 0.0, 4, World, true, |_, _| recorded(include_bytes!("../media/beacon.pcm"));
LoopHeart:      1, -18.0, 1.0, 9.0, 225, 0.0, 0.0, 0.0, 1, Cue, true, |r, _| loop_heart(r);
LoopRocket:     1, -16.0, 7.0, 150.0, 170, 0.12, 0.0, 0.0, 3, World, true, |r, _| loop_rocket(r);
LoopWrap:       1, -26.0, 3.0, 24.0, 150, 0.05, 0.0, 0.0, 3, World, true, |r, _| loop_wrap(r);
LoopMedkit:     1, -25.0, 3.0, 24.0, 150, 0.05, 0.0, 0.0, 3, World, true, |r, _| loop_medkit(r);
LoopCharge:     1, -24.0, 3.0, 28.0, 150, 0.08, 0.0, 0.0, 3, World, false, |_, _| recorded(include_bytes!("../media/drink.pcm"));
// ---- vehicles
TruckLow:       1, -15.5, 12.0, 280.0, 165, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::truck_low(r);
TruckHigh:      1, -14.5, 12.0, 280.0, 165, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::truck_high(r);
BuggyLow:       1, -16.5, 12.0, 280.0, 165, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::buggy_low(r);
BuggyHigh:      1, -15.0, 12.0, 280.0, 165, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::buggy_high(r);
SkiffLow:       1, -16.5, 12.0, 280.0, 165, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::skiff_low(r);
SkiffHigh:      1, -15.0, 12.0, 280.0, 165, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::skiff_high(r);
GearWhine:      1, -21.0, 9.0, 120.0, 130, 0.06, 0.0, 0.0, 4, World, true, |r, _| vehicle::gear_whine(r);
BedRattle:      1, -21.0, 8.0, 110.0, 130, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::bed_rattle(r);
RollLoose:      1, -21.0, 8.0, 120.0, 125, 0.05, 0.0, 0.0, 4, World, true, |r, _| vehicle::roll_loose(r);
RollHard:       1, -22.0, 8.0, 120.0, 125, 0.05, 0.0, 0.0, 4, World, true, |r, _| vehicle::roll_hard(r);
TyreSqueal:     1, -18.0, 10.0, 180.0, 135, 0.14, 0.0, 0.0, 4, World, true, |r, _| vehicle::squeal(r);
TyreScrub:      1, -18.5, 9.0, 130.0, 135, 0.06, 0.0, 0.0, 4, World, true, |r, _| vehicle::scrub(r);
HullWash:       1, -19.0, 9.0, 130.0, 125, 0.05, 0.0, 0.0, 4, World, true, |r, _| vehicle::hull_wash(r);
HornTruck:      1, -13.0, 16.0, 420.0, 160, 0.22, 0.0, 0.0, 4, World, true, |r, _| vehicle::horn_truck(r);
HornBuggy:      1, -14.0, 14.0, 340.0, 160, 0.20, 0.0, 0.0, 4, World, true, |r, _| vehicle::horn_buggy(r);
HornSkiff:      1, -14.0, 16.0, 420.0, 160, 0.24, 0.0, 0.0, 4, World, true, |r, _| vehicle::horn_skiff(r);
VehicleFire:    1, -20.0, 5.0, 70.0, 150, 0.06, 0.0, 0.0, 4, World, true, |r, _| vehicle::fire(r);
VehicleVent:    1, -17.0, 7.0, 90.0, 185, 0.10, 0.0, 0.0, 4, World, true, |r, _| vehicle::vent(r);
VehicleDoor:    3, -21.0, 5.0, 60.0, 150, 0.10, 0.03, 0.0, 4, World, false, |r, _| vehicle::door(r);
VehicleHop:     3, -23.0, 4.0, 45.0, 150, 0.06, 0.04, 0.0, 4, World, false, |r, _| vehicle::hop(r);
StartTruck:     2, -16.0, 9.0, 170.0, 168, 0.10, 0.02, 0.0, 3, World, false, |r, _| vehicle::start_truck(r);
StartBuggy:     2, -16.5, 9.0, 170.0, 168, 0.10, 0.02, 0.0, 3, World, false, |r, _| vehicle::start_buggy(r);
StartSkiff:     2, -16.5, 9.0, 170.0, 168, 0.10, 0.02, 0.0, 3, World, false, |r, _| vehicle::start_skiff(r);
EngineStop:     2, -20.0, 7.0, 90.0, 140, 0.08, 0.03, 0.0, 3, World, false, |r, _| vehicle::stop(r);
EngineStall:    2, -18.0, 8.0, 120.0, 150, 0.10, 0.03, 0.0, 3, World, false, |r, _| vehicle::stall(r);
ShiftTruck:     3, -25.0, 5.0, 50.0, 120, 0.06, 0.03, 0.0, 3, World, false, |r, _| vehicle::shift_truck(r);
ShiftBuggy:     3, -27.0, 5.0, 45.0, 120, 0.05, 0.03, 0.0, 3, World, false, |r, _| vehicle::shift_buggy(r);
CrashLight:     4, -17.0, 7.0, 110.0, 160, 0.12, 0.05, 0.1, 4, World, false, |r, _| vehicle::crash_light(r);
CrashHeavy:     3, -11.5, 10.0, 240.0, 200, 0.18, 0.03, 0.6, 3, World, false, |r, _| vehicle::crash_heavy(r);
WheelsDown:     3, -17.0, 7.0, 100.0, 150, 0.08, 0.04, 0.1, 3, World, false, |r, _| vehicle::wheels_down(r);
HullSlap:       4, -16.5, 8.0, 130.0, 150, 0.12, 0.05, 0.1, 3, World, false, |r, _| vehicle::hull_slap(r);
Plunge:         2, -15.5, 9.0, 140.0, 150, 0.14, 0.04, 0.2, 3, World, false, |r, _| vehicle::plunge(r);
RamBody:        3, -15.0, 7.0, 90.0, 190, 0.08, 0.04, 0.2, 3, World, false, |r, _| vehicle::ram(r);
VehicleSteam:   2, -19.0, 6.0, 80.0, 155, 0.08, 0.03, 0.0, 3, World, false, |r, _| vehicle::steam(r);
VehicleIgnite:  2, -16.0, 8.0, 120.0, 170, 0.12, 0.03, 0.2, 3, World, false, |r, _| vehicle::ignite(r);
VehicleAlarm:   1, -13.5, 9.0, 130.0, 215, 0.12, 0.0, 0.3, 3, World, false, |r, _| vehicle::alarm(r);
HotTick:        4, -20.0, 6.0, 60.0, 180, 0.08, 0.02, 0.0, 4, World, false, |r, _| vehicle::hot_tick(r);
WreckFall:      2, -16.5, 10.0, 180.0, 150, 0.18, 0.05, 0.2, 3, World, false, |r, _| vehicle::wreck(r);
VehicleRighted: 2, -17.5, 7.0, 90.0, 150, 0.08, 0.03, 0.0, 2, World, false, |r, _| vehicle::righted(r);
Refuel:         2, -22.0, 5.0, 45.0, 150, 0.06, 0.02, 0.0, 2, World, false, |r, _| vehicle::refuel(r);
// ---- people in water
SwimEnter:      4, -20.0, 5.0, 50.0, 150, 0.06, 0.04, 0.0, 3, World, false, |r, _| water::slip_in(r);
SwimPlunge:     5, -15.0, 8.0, 95.0, 165, 0.12, 0.04, 0.2, 3, World, false, |r, _| water::plunge(r);
SwimStroke:     6, -21.5, 6.0, 48.0, 150, 0.05, 0.05, 0.0, 5, World, false, |r, _| water::stroke(r);
SwimCrawl:      6, -18.5, 7.0, 60.0, 155, 0.06, 0.05, 0.0, 5, World, false, |r, _| water::crawl(r);
SwimHandOut:    5, -25.0, 5.0, 32.0, 110, 0.05, 0.06, 0.0, 4, World, false, |r, _| water::hand_out(r);
SwimTread:      5, -26.0, 5.0, 28.0, 100, 0.04, 0.07, 0.0, 3, World, false, |r, _| water::tread(r);
SwimExit:       4, -20.0, 5.0, 45.0, 145, 0.06, 0.04, 0.0, 3, World, false, |r, _| water::climb_out(r);
SwimSurface:    4, -22.0, 1.0, 9.0, 150, 0.04, 0.04, 0.0, 1, World, false, |r, _| water::surface(r);
Drip:           6, -34.0, 3.0, 16.0, 40, 0.08, 0.10, 0.0, 4, World, false, |r, _| water::drip(r);
WadeAnkle:      6, -18.0, 8.0, 54.0, 160, 0.05, 0.06, 0.0, 6, World, false, |r, _| water::wade(r, 0);
WadeKnee:       6, -17.5, 8.0, 54.0, 160, 0.06, 0.06, 0.0, 6, World, false, |r, _| water::wade(r, 1);
WadeWaist:      6, -18.0, 8.0, 50.0, 160, 0.05, 0.06, 0.0, 6, World, false, |r, _| water::wade(r, 2);
LoopWash:       1, -25.0, 1.0, 9.0, 90, 0.0, 0.0, 0.0, 1, World, true, |r, _| water::along(r);
LoopBelow:      1, -23.0, 1.0, 9.0, 120, 0.0, 0.0, 0.0, 1, Cue, true, |r, _| water::below(r);
// ---- food and fuel
EatApple:       4, -23.0, 2.5, 20.0, 150, 0.04, 0.03, 0.0, 3, World, false, |r, _| sandbox::apple(r);
EatBerries:     4, -26.0, 2.5, 16.0, 150, 0.04, 0.03, 0.0, 3, World, false, |r, _| sandbox::berries(r);
EatMushroom:    4, -26.0, 2.5, 16.0, 150, 0.04, 0.03, 0.0, 3, World, false, |r, _| sandbox::mushroom(r);
EatCabbage:     4, -23.5, 2.5, 20.0, 150, 0.04, 0.03, 0.0, 3, World, false, |r, _| sandbox::cabbage(r);
FuelHoled:      4, -18.0, 5.0, 75.0, 170, 0.14, 0.04, 0.0, 3, World, false, |r, _| sandbox::holed(r);
FuelBell:       4, -16.3, 11.5, 170.0, 215, 0.12, 0.01, 0.2, 3, World, false, |r, _| sandbox::alarm_bell(r);
Fireball:       4, -13.5, 11.0, 200.0, 175, 0.20, 0.04, 0.4, 3, World, false, |r, _| sandbox::fireball(r);
FireOut:        2, -24.0, 4.0, 40.0, 90, 0.08, 0.04, 0.0, 2, World, false, |r, _| sandbox::quenched(r);
Nozzle:         3, -23.0, 4.0, 40.0, 130, 0.08, 0.03, 0.0, 2, World, false, |r, _| sandbox::nozzle(r);
LoopLeak:       1, -22.0, 4.0, 40.0, 140, 0.06, 0.0, 0.0, 4, World, true, |r, _| sandbox::leak(r);
LoopBoil:       1, -26.0, 7.0, 80.0, 180, 0.10, 0.0, 0.0, 4, World, true, |r, _| sandbox::boil(r);
LoopHose:       1, -26.0, 3.0, 26.0, 110, 0.04, 0.0, 0.0, 2, World, true, |r, _| sandbox::hose(r);
// ---- charge pools
PoolIn:         4, -20.0, 4.0, 40.0, 145, 0.06, 0.03, 0.0, 3, World, false, |r, _| sandbox::pool_in(r);
PoolOut:        4, -21.0, 4.0, 40.0, 140, 0.06, 0.03, 0.0, 3, World, false, |r, _| sandbox::pool_out(r);
PoolPulse:      4, -15.5, 8.0, 52.0, 150, 0.12, 0.0, 0.0, 4, World, false, |r, _| sandbox::pool_pulse(r);
CellBurst:      4, -15.5, 5.0, 75.0, 175, 0.14, 0.03, 0.2, 3, World, false, |r, _| sandbox::cell_burst(r);
LoopPool:       1, -27.0, 4.0, 34.0, 100, 0.04, 0.0, 0.0, 4, World, true, |r, _| sandbox::pool_rest(r);
// ---- cargo lines
LineOn:         4, -18.0, 5.0, 60.0, 155, 0.10, 0.03, 0.0, 3, World, false, |r, _| sandbox::line_on(r);
LineOff:        4, -19.0, 5.0, 60.0, 150, 0.12, 0.03, 0.0, 3, World, false, |r, _| sandbox::line_off(r);
LineBrake:      4, -19.0, 6.0, 80.0, 150, 0.10, 0.03, 0.0, 3, World, false, |r, _| sandbox::line_brake(r);
LineHit:        3, -16.0, 5.0, 70.0, 165, 0.12, 0.03, 0.0, 3, World, false, |r, _| sandbox::line_hit(r);
LineSnap:       4, -11.5, 12.0, 260.0, 205, 0.20, 0.02, 0.4, 2, World, false, |r, _| sandbox::line_snap(r);
LoopTrolley:    1, -9.5, 9.0, 110.0, 165, 0.08, 0.0, 0.0, 4, World, true, |r, _| sandbox::trolley(r);
// ---- small containers, and what furniture is full of
SearchFridge: 4, -16.5, 3.5, 24.0, 140, 0.06, 0.03, 0.0, 3, World, false, |r, _| rooms::search(r, 0);
OpenFridge: 3, -19.0, 3.0, 28.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| rooms::opened(r, 0);
SearchTill: 4, -16.0, 3.5, 24.0, 140, 0.06, 0.03, 0.0, 3, World, false, |r, _| rooms::search(r, 1);
OpenTill: 3, -19.0, 3.0, 28.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| rooms::opened(r, 1);
SearchToolBag: 4, -16.5, 3.5, 24.0, 140, 0.06, 0.03, 0.0, 3, World, false, |r, _| rooms::search(r, 2);
OpenToolBag: 3, -19.0, 3.0, 28.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| rooms::opened(r, 2);
SearchCoolBox: 4, -17.0, 3.5, 24.0, 140, 0.06, 0.03, 0.0, 3, World, false, |r, _| rooms::search(r, 3);
OpenCoolBox: 3, -19.0, 3.0, 28.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| rooms::opened(r, 3);
BrokeTimber: 4, -18.5, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 0);
BrokeCrockery: 4, -19.0, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 1);
BrokeBooks: 4, -19.0, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 2);
BrokeGoods: 4, -18.5, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 3);
BrokeCushion: 4, -20.0, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 4);
BrokeScreen: 4, -18.0, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 5);
BrokePlumbing: 4, -19.0, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 6);
BrokeAppliance: 4, -17.5, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 7);
BrokeLamp: 4, -21.0, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 8);
BrokeTin: 4, -19.0, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 9);
BrokeStraw: 4, -20.5, 5.0, 60.0, 130, 0.12, 0.04, 0.0, 3, World, false, |r, _| rooms::broke(r, 10);
// ---- fishing
RodCast:        4, -12.0, 9.0, 95.0, 160, 0.10, 0.03, 0.0, 3, World, false, |r, _| fish::cast(r);
LurePlop:       4, -22.0, 4.0, 36.0, 120, 0.08, 0.04, 0.0, 2, World, false, |r, _| fish::plop(r);
LureTap:        3, -24.0, 3.0, 22.0, 110, 0.06, 0.04, 0.0, 2, World, false, |r, _| fish::tap(r);
LureBack:       3, -22.5, 3.0, 24.0, 120, 0.05, 0.02, 0.0, 2, World, false, |r, _| fish::wind_in(r);
FishNibble:     5, -27.0, 2.5, 14.0, 200, 0.05, 0.05, 0.0, 2, Cue, false, |r, _| fish::nibble(r);
FishBite:       4, -11.5, 3.0, 20.0, 250, 0.08, 0.0, 0.6, 1, Cue, false, |r, _| fish::bite(r);
FishHook:       4, -17.0, 3.5, 30.0, 180, 0.07, 0.03, 0.0, 2, World, false, |r, _| fish::hook(r);
FishPull:       4, -16.5, 3.5, 30.0, 200, 0.06, 0.02, 0.0, 2, World, false, |r, _| fish::pull(r);
FishSnap:       4, -15.5, 3.5, 32.0, 200, 0.08, 0.03, 0.2, 2, World, false, |r, _| fish::snapped(r);
FishAway:       4, -20.5, 3.5, 30.0, 150, 0.08, 0.03, 0.0, 2, World, false, |r, _| fish::away(r);
FishLeap:       4, -12.0, 9.0, 95.0, 180, 0.12, 0.03, 0.0, 3, World, false, |r, _| fish::leap(r);
FishCatch:      4, -18.5, 3.0, 24.0, 160, 0.06, 0.03, 0.0, 2, World, false, |r, _| fish::catch(r);
RodTaken:       3, -20.0, 3.0, 26.0, 140, 0.08, 0.02, 0.0, 2, World, false, |r, _| fish::rod_taken(r);
FishBonus:      2, -20.0, 1.0, 9.0, 215, 0.14, 0.0, 0.0, 1, Cue, false, |r, _| fish::effect(r);
LineStrain:     5, -19.0, 2.5, 18.0, 205, 0.05, 0.03, 0.0, 3, World, false, |r, _| fish::strain(r);
LoopReel:       1, -21.0, 3.0, 26.0, 190, 0.05, 0.0, 0.0, 3, World, true, |r, _| fish::reel(r);
LoopRipple:     1, -23.0, 7.0, 38.0, 100, 0.06, 0.0, 0.0, 3, World, true, |r, _| fish::ripple(r);
RodWind:        3, -24.0, 3.0, 24.0, 130, 0.05, 0.03, 0.0, 2, World, false, |r, _| fish::wind(r);
FishShow:       2, -19.5, 1.0, 9.0, 215, 0.14, 0.0, 0.0, 1, Cue, false, |r, _| fish::show(r);
// ---- a felled tree
TreeCrack:      4, -14.0, 9.0, 140.0, 150, 0.14, 0.05, 0.2, 3, World, false, |r, _| tree::crack(r);
TreeFall:       3, -16.0, 11.0, 130.0, 140, 0.10, 0.04, 0.0, 3, World, false, |r, _| tree::fall(r);
TreeLand:       4, -9.5, 15.0, 165.0, 175, 0.20, 0.04, 0.3, 4, World, false, |r, _| tree::land(r);
TreeCrown:      4, -13.5, 13.0, 170.0, 130, 0.12, 0.05, 0.0, 3, World, false, |r, _| tree::crown(r);
TreeLogs:       4, -19.0, 7.0, 90.0, 115, 0.12, 0.05, 0.0, 3, World, false, |r, _| tree::logs(r);
// ---- buried caches
DigEarth:       5, -18.5, 5.0, 45.0, 130, 0.08, 0.04, 0.0, 3, World, false, |r, _| dig::dig(r);
DigTin:         3, -17.0, 6.0, 60.0, 150, 0.10, 0.03, 0.0, 2, World, false, |r, _| dig::tin(r);
CacheOpen:      2, -17.0, 5.0, 50.0, 170, 0.12, 0.02, 0.0, 2, World, false, |r, _| dig::cache(r);
ChartFound:     2, -22.0, 1.0, 9.0, 200, 0.08, 0.0, 0.0, 1, Cue, false, |r, _| dig::chart(r);
// ---- real gun types
ShotBattle:     5, -11.5, 8.0, 240.0, 205, 0.18, 0.015, 0.8, 8, World, false, |r, _| guns::blast(r, &guns::BATTLE);
TailBattle:     4, -21.0, 20.0, 400.0, 96, 0.10, 0.03, 0.3, 5, World, false, |r, _| tail(r, 1.35, 2000.0, 0.21, 0.9);
FarBattle:      4, -16.5, 85.0, 1100.0, 156, 0.30, 0.03, 0.1, 6, World, false, |r, _| guns::cracked(r, 78.0, 1350.0, 0.06, 0.55, 0.5, 0.055);
CaseLarge:      6, -32.0, 2.0, 14.0, 22, 0.15, 0.05, 0.0, 4, World, false, |r, _| guns::case(r, 2650.0, true);
CaseSoft:       5, -40.0, 2.0, 10.0, 18, 0.05, 0.06, 0.0, 3, World, false, |r, _| guns::case(r, 3000.0, false);
MagOutBattle:   3, -23.0, 3.0, 36.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 930.0);
MagInBattle:    3, -20.5, 3.0, 38.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 930.0);
BoltBattle:     3, -20.5, 3.0, 38.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 930.0);
DrawBattle:     3, -24.5, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 3, World, false, |r, _| guns::draw(r, 880.0, 0.32);
DryBattle:      3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 930.0);
ShotRotary:     6, -12.0, 9.0, 260.0, 205, 0.14, 0.02, 0.8, 8, World, false, |r, _| guns::blast(r, &guns::ROTARY);
FarRotary:      5, -17.5, 75.0, 1000.0, 156, 0.26, 0.03, 0.1, 6, World, false, |r, _| guns::away(r, 72.0, 1800.0, 0.031, 0.10);
LoopSpin:       1, -15.0, 16.0, 130.0, 190, 0.08, 0.0, 0.0, 3, World, true, |r, _| guns::spin(r);
SpinOn:         3, -14.5, 16.0, 110.0, 150, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::clutch(r, false);
SpinOff:        3, -23.5, 4.0, 45.0, 140, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::clutch(r, true);
DrawRotary:     3, -22.0, 3.0, 30.0, 95, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw_heavy(r, 0.55);
DryRotary:      3, -23.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 620.0);
RocketOut:      3, -23.0, 3.0, 34.0, 130, 0.08, 0.02, 0.0, 2, World, false, |r, _| guns::round_out(r);
RocketIn:       3, -19.5, 3.0, 40.0, 135, 0.10, 0.02, 0.0, 2, World, false, |r, _| guns::round_in(r);
RocketLock:     3, -22.0, 3.0, 38.0, 130, 0.08, 0.02, 0.0, 2, World, false, |r, _| guns::round_lock(r);
DrawRocket:     3, -23.0, 3.0, 28.0, 92, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw(r, 600.0, 0.45);
DryRocket:      3, -23.5, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 760.0);
ShotSpas: 4, -9.3, 8.5, 250.0, 205, 0.18, 0.015, 0.8, 7, World, false, |r, _| guns::blast(r, &guns::SPAS);
FarSpas: 4, -15.5, 70.0, 1000.0, 156, 0.30, 0.03, 0.1, 5, World, false, |r, _| guns::away(r, 38.0, 1500.0, 0.060, 0.95);
DrawSpas: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 3, World, false, |r, _| guns::draw(r, 640.0, 0.46);
DrySpas: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 640.0);
ShotBullpup: 6, -12.8, 7.5, 235.0, 205, 0.18, 0.015, 0.8, 7, World, false, |r, _| guns::blast(r, &guns::AUG);
FarBullpup: 4, -17.5, 75.0, 1000.0, 156, 0.30, 0.03, 0.1, 5, World, false, |r, _| guns::cracked(r, 142.0, 1200.0, 0.028, 0.34, 0.4, 0.03);
MagOutBullpup: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 1180.0);
MagInBullpup: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 1180.0);
BoltBullpup: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 1180.0);
DrawBullpup: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 3, World, false, |r, _| guns::draw(r, 1100.0, 0.32);
DryBullpup: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 1180.0);
ShotCompact: 6, -14.0, 6.5, 210.0, 205, 0.18, 0.015, 0.8, 7, World, false, |r, _| guns::blast(r, &guns::P90);
FarCompact: 4, -19.0, 65.0, 900.0, 156, 0.30, 0.03, 0.1, 5, World, false, |r, _| guns::away(r, 172.0, 3000.0, 0.012, 0.1);
MagOutCompact: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 1350.0);
MagInCompact: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 1350.0);
BoltCompact: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 1350.0);
DrawCompact: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 3, World, false, |r, _| guns::draw(r, 1250.0, 0.26);
DryCompact: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 1350.0);
ShotCombat: 5, -10.5, 8.0, 240.0, 205, 0.18, 0.015, 0.8, 7, World, false, |r, _| guns::blast(r, &guns::BOX12);
FarCombat: 4, -16.3, 70.0, 1000.0, 156, 0.30, 0.03, 0.1, 5, World, false, |r, _| guns::away(r, 60.0, 1300.0, 0.046, 0.42);
MagOutCombat: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 700.0);
MagInCombat: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 700.0);
BoltCombat: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 700.0);
DrawCombat: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 3, World, false, |r, _| guns::draw(r, 720.0, 0.38);
DryCombat: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 700.0);
MagOutSmg: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_out(r, 820.0);
MagInSmg: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::mag_in(r, 820.0);
BoltSmg: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 3, World, false, |r, _| guns::bolt(r, 820.0);
DrawSmg: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 3, World, false, |r, _| guns::draw(r, 860.0, 0.22);
DrySmg: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 820.0);
DryPistol: 3, -25.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 1250.0);
DryShotgun: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 700.0);
DrySniper: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 900.0);
// ---- machines that move by themselves
LoopDiesel:     1, -28.0, 45.0, 290.0, 150, 0.08, 0.0, 0.0, 3, World, true, |r, _| mover_fx::diesel(r);
LoopReelWheat:  1, -29.0, 16.0, 95.0, 110, 0.04, 0.0, 0.0, 3, World, true, |r, _| mover_fx::reel(r);
LoopDrum:       1, -25.0, 38.0, 280.0, 150, 0.12, 0.0, 0.0, 2, World, true, |r, _| mover_fx::drum(r);
MoverEngage:    3, -21.0, 15.0, 170.0, 170, 0.15, 0.03, 0.0, 3, World, false, |r, _| mover_fx::engage(r);
MoverHorn:      6, -20.0, 38.0, 270.0, 180, 0.20, 0.01, 0.0, 2, World, false, |r, k| mover_fx::hoot(r, k);
MoverSettle:    3, -19.0, 20.0, 220.0, 170, 0.20, 0.03, 0.0, 2, World, false, |r, _| mover_fx::settle(r);
// ---- a flock goes up: somebody is there
GullWings:      4, -18.5, 13.0, 150.0, 120, 0.22, 0.06, 0.2, 3, World, false, |r, _| wings(r);
GullCry:        4, -21.0, 14.0, 170.0, 110, 0.30, 0.06, 0.0, 3, World, false, gull;
SmallWings:     3, -21.0, 7.0, 70.0, 110, 0.16, 0.08, 0.0, 3, World, false, |r, _| flutter(r);
CrowCaw:        4, -19.5, 16.0, 190.0, 110, 0.30, 0.07, 0.0, 3, World, false, |r, _| caw(r);
SparrowChirp:   4, -23.0, 7.0, 75.0, 90, 0.20, 0.08, 0.0, 3, World, false, |r, _| chirps(r);
FeatherPuff:    3, -20.0, 9.0, 85.0, 130, 0.14, 0.05, 0.0, 3, World, false, |r, _| feather_puff(r);
// ---- small things that roll, tip and crumble: heard by whoever is near
BallAir:        4, -20.0, 5.0, 46.0, 120, 0.12, 0.05, 0.0, 3, World, false, |r, _| ball(r, 168.0, 0.075);
BallHard:       4, -19.0, 5.0, 46.0, 120, 0.12, 0.05, 0.0, 3, World, false, |r, _| ball(r, 232.0, 0.035);
ConeKnock:      4, -19.5, 5.0, 50.0, 130, 0.12, 0.06, 0.0, 3, World, false, |r, _| cone(r);
BottleRing:     4, -21.0, 5.0, 48.0, 120, 0.14, 0.09, 0.0, 3, World, false, |r, _| bottle(r);
TinClank:       4, -21.0, 5.0, 48.0, 120, 0.14, 0.09, 0.0, 3, World, false, |r, _| tin(r);
PailKnock:      3, -21.0, 4.0, 42.0, 120, 0.12, 0.06, 0.0, 2, World, false, |r, _| pail(r);
SandFall:       3, -22.0, 4.0, 34.0, 120, 0.08, 0.05, 0.0, 2, World, false, |r, _| sand_fall(r);
// ---- things that move people, and the fire that mends them
HookShot:       4, -15.0, 6.0, 130.0, 170, 0.14, 0.04, 0.4, 3, World, false, |r, _| gadget::shot(r);
HookBite:       4, -17.0, 6.0, 90.0, 160, 0.12, 0.04, 0.2, 3, World, false, |r, _| gadget::bite(r);
HookMiss:       3, -22.0, 4.0, 40.0, 130, 0.08, 0.04, 0.0, 2, World, false, |r, _| gadget::miss(r);
HookOff:        3, -21.5, 4.0, 45.0, 130, 0.08, 0.04, 0.0, 2, World, false, |r, _| gadget::off(r);
LoopWinch:      1, -14.0, 8.0, 95.0, 175, 0.08, 0.0, 0.0, 3, World, true, |r, _| gadget::winch(r);
PadSet:         3, -19.0, 5.0, 60.0, 140, 0.10, 0.04, 0.0, 2, World, false, |r, _| gadget::pad_set(r);
PadThrow:       4, -12.5, 9.0, 160.0, 190, 0.20, 0.04, 0.5, 3, World, false, |r, _| gadget::pad_throw(r);
PadBreak:       3, -16.5, 7.0, 100.0, 150, 0.16, 0.05, 0.2, 2, World, false, |r, _| gadget::pad_break(r);
Trampoline:     4, -17.0, 6.0, 80.0, 150, 0.12, 0.05, 0.2, 3, World, false, |r, _| gadget::bounce(r);
HoleGurgle:     4, -19.0, 8.0, 90.0, 170, 0.16, 0.04, 0.0, 3, World, false, |r, _| gadget::gurgle(r);
HoleJet:        4, -12.3, 11.0, 120.0, 180, 0.22, 0.04, 0.4, 3, World, false, |r, _| gadget::jet(r);
FireLight:      3, -21.0, 4.0, 45.0, 130, 0.08, 0.04, 0.0, 2, World, false, |r, _| gadget::light(r);
LoopCampfire:   1, -19.0, 6.0, 60.0, 110, 0.08, 0.0, 0.0, 3, World, true, |r, _| gadget::campfire(r);
// ---- a fuel stop comes down
RoofGroan:      4, -14.5, 13.0, 170.0, 195, 0.18, 0.05, 0.0, 3, World, false, |r, _| roof::groan(r);
RoofTear:       4, -15.5, 11.0, 140.0, 180, 0.18, 0.05, 0.0, 3, World, false, |r, _| roof::tear(r);
RoofSlab:       4, -8.0, 24.0, 420.0, 235, 0.30, 0.03, 0.8, 3, World, false, |r, _| roof::slab(r);
// ---- grenades
FuseTick:       4, -17.0, 5.0, 16.0, 235, 0.02, 0.01, 0.3, 4, World, false, |r, _| guns::fuse(r);
AirPush:        4, -9.5, 11.0, 260.0, 235, 0.30, 0.03, 0.9, 3, World, false, |r, _| guns::push(r);
// ---- the body
CrouchDown:     5, -31.0, 4.0, 22.0, 90, 0.03, 0.05, 0.0, 4, World, false, |r, _| body_fx::crouch(r, true);
CrouchUp:       5, -33.5, 4.0, 18.0, 80, 0.03, 0.05, 0.0, 4, World, false, |r, _| body_fx::crouch(r, false);
AimOn:          5, -34.0, 2.5, 12.0, 60, 0.02, 0.04, 0.0, 2, World, false, |r, _| body_fx::aim(r, true);
AimOff:         4, -37.0, 2.5, 10.0, 50, 0.02, 0.04, 0.0, 2, World, false, |r, _| body_fx::aim(r, false);
LoopSkid:       1, -24.0, 6.0, 42.0, 165, 0.05, 0.0, 0.0, 4, World, true, |r, _| body_fx::skid(r);
LoopCrop:       1, -23.0, 7.0, 60.0, 155, 0.03, 0.0, 0.0, 5, World, true, |r, _| body_fx::crop(r);
LoopBrush:      1, -26.0, 5.0, 32.0, 150, 0.03, 0.0, 0.0, 5, World, true, |r, _| body_fx::brush(r);
// ---- end of a match
RecapPlace:     4, -22.0, 1.0, 9.0, 250, 0.08, 0.01, 0.0, 1, Cue, false, |r, _| recap::place(r);
RecapTag:       3, -30.0, 1.0, 9.0, 240, 0.0, 0.02, 0.0, 1, Cue, false, |r, _| recap::tag(r);
RecapLine:      6, -26.0, 1.0, 9.0, 245, 0.05, 0.0, 0.0, 2, Cue, false, |r, _| recap::line(r);
RecapDone:      2, -22.0, 1.0, 9.0, 250, 0.12, 0.0, 0.1, 1, Cue, false, |r, _| recap::done(r);
RankUp:         1, -16.5, 1.0, 9.0, 255, 0.16, 0.0, 0.5, 1, Cue, false, |r, _| recap::rank(r, 0);
RankUpAgain:    1, -17.5, 1.0, 9.0, 255, 0.16, 0.0, 0.4, 1, Cue, false, |r, _| recap::rank(r, 1);
RankUpThird:    1, -17.0, 1.0, 9.0, 255, 0.16, 0.0, 0.4, 1, Cue, false, |r, _| recap::rank(r, 2);
WinLine:        1, -15.5, 1.0, 9.0, 255, 0.20, 0.0, 0.5, 1, Cue, false, |r, _| recap::win_line(r);
PlaceName:      2, -25.0, 1.0, 9.0, 215, 0.14, 0.0, 0.0, 1, Cue, false, |r, _| recap::arrive(r);
// ---- doors: wood, metal
DoorOpenWood: 4, -14.0, 4.0, 46.0, 160, 0.12, 0.03, 0.0, 4, World, false, |r, _| door::open(r, false);
DoorOpenMetal: 4, -14.0, 4.0, 46.0, 160, 0.16, 0.03, 0.0, 4, World, false, |r, _| door::open(r, true);
DoorBurstWood: 4, -12.5, 5.0, 64.0, 175, 0.12, 0.03, 0.0, 4, World, false, |r, _| door::burst(r, false);
DoorBurstMetal: 4, -12.5, 5.0, 64.0, 175, 0.16, 0.03, 0.0, 4, World, false, |r, _| door::burst(r, true);
DoorCloseWood: 4, -23.0, 4.0, 36.0, 140, 0.12, 0.03, 0.0, 4, World, false, |r, _| door::close(r, false);
DoorCloseMetal: 4, -23.0, 4.0, 36.0, 140, 0.16, 0.03, 0.0, 4, World, false, |r, _| door::close(r, true);
DoorShutWood: 5, -16.0, 4.0, 46.0, 165, 0.12, 0.03, 0.0, 4, World, false, |r, _| door::shut(r, false);
DoorShutMetal: 5, -16.0, 4.0, 46.0, 165, 0.16, 0.03, 0.0, 4, World, false, |r, _| door::shut(r, true);
DoorStopWood: 4, -20.5, 4.0, 42.0, 145, 0.12, 0.03, 0.0, 4, World, false, |r, _| door::stop(r, false);
DoorStopMetal: 4, -20.5, 4.0, 42.0, 145, 0.16, 0.03, 0.0, 4, World, false, |r, _| door::stop(r, true);
DoorKnockWood: 4, -19.0, 4.0, 34.0, 150, 0.12, 0.03, 0.0, 4, World, false, |r, _| door::knock(r, false);
DoorKnockMetal: 4, -19.0, 4.0, 34.0, 150, 0.16, 0.03, 0.0, 4, World, false, |r, _| door::knock(r, true);
DoorRattleWood: 4, -17.0, 4.0, 34.0, 150, 0.12, 0.03, 0.0, 4, World, false, |r, _| door::rattle(r, false);
DoorRattleMetal: 4, -17.0, 4.0, 34.0, 150, 0.16, 0.03, 0.0, 4, World, false, |r, _| door::rattle(r, true);
// ---- the plane
PlaneLow:       1, -14.0, 16.0, 420.0, 172, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::plane_low(r);
PlaneHigh:      1, -13.0, 16.0, 420.0, 172, 0.08, 0.0, 0.0, 4, World, true, |r, _| vehicle::plane_high(r);
StartPlane:     2, -15.5, 10.0, 190.0, 168, 0.10, 0.02, 0.0, 3, World, false, |r, _| vehicle::start_plane(r);
// what hills and houses throw back of a far shot: no crack left, the edge smeared over the whole slope
EchoSmall: 4, -23.0, 60.0, 900.0, 92, 0.24, 0.04, 0.0, 5, World, false, |r, _| guns::answer(r, 140.0, 1500.0, 0.030);
EchoRifle: 4, -20.5, 60.0, 900.0, 94, 0.28, 0.04, 0.0, 7, World, false, |r, _| guns::answer(r, 92.0, 1200.0, 0.055);
EchoBoom: 4, -19.0, 60.0, 900.0, 94, 0.32, 0.04, 0.0, 6, World, false, |r, _| guns::answer(r, 52.0, 700.0, 0.110);
GliderSnap: 3, -16.0, 5.0, 70.0, 172, 0.06, 0.03, 0.3, 4, World, false, |r, _| glider_snap(r);
LoopLines: 1, -20.0, 5.0, 60.0, 82, 0.0, 0.0, 0.0, 2, World, true, |r, _| loop_lines(r);
// Desert Eagle, .50 and FAMAS types, and a revolver
ShotHeavyPistol: 5, -11.2, 7.5, 230.0, 205, 0.18, 0.015, 0.8, 5, World, false, |r, _| guns::blast(r, &guns::HEAVY_PISTOL);
FarHeavyPistol: 4, -17.4, 55.0, 900.0, 156, 0.30, 0.03, 0.1, 4, World, false, |r, _| guns::away(r, 108.0, 3200.0, 0.060, 0.75);
MagOutHeavyPistol: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::mag_out(r, 1260.0);
MagInHeavyPistol: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::mag_in(r, 1260.0);
BoltHeavyPistol: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::bolt(r, 1260.0);
DrawHeavyPistol: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw(r, 1180.0, 0.28);
DryHeavyPistol: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 1210.0);
ShotHeavySniper: 4, -7.8, 12.0, 380.0, 205, 0.18, 0.015, 0.8, 3, World, false, |r, _| guns::blast(r, &guns::HEAVY_SNIPER);
FarHeavySniper: 4, -14.6, 100.0, 1200.0, 156, 0.30, 0.03, 0.1, 4, World, false, |r, _| guns::cracked(r, 40.0, 1000.0, 0.130, 1.00, 0.85, 0.120);
MagOutHeavySniper: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::mag_out(r, 520.0);
MagInHeavySniper: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::mag_in(r, 520.0);
BoltHeavySniper: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::bolt(r, 520.0);
DrawHeavySniper: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw(r, 500.0, 0.55);
DryHeavySniper: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 500.0);
ShotBurstRifle: 6, -12.9, 7.5, 230.0, 205, 0.18, 0.015, 0.8, 7, World, false, |r, _| guns::blast(r, &guns::BURST_RIFLE);
FarBurstRifle: 4, -17.8, 65.0, 950.0, 156, 0.30, 0.03, 0.1, 4, World, false, |r, _| guns::cracked(r, 190.0, 4200.0, 0.014, 0.18, 0.75, 0.018);
MagOutBurstRifle: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::mag_out(r, 1050.0);
MagInBurstRifle: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::mag_in(r, 1050.0);
BoltBurstRifle: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::bolt(r, 1050.0);
DrawBurstRifle: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw(r, 980.0, 0.3);
DryBurstRifle: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 1090.0);
ShotRevolver: 5, -10.9, 7.5, 240.0, 205, 0.18, 0.015, 0.8, 5, World, false, |r, _| guns::blast(r, &guns::REVOLVER);
FarRevolver: 4, -17.0, 55.0, 900.0, 156, 0.30, 0.03, 0.1, 4, World, false, |r, _| guns::cracked(r, 124.0, 3000.0, 0.040, 0.90, 0.60, 0.012);
MagOutRevolver: 3, -23.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::cylinder_out(r);
MagInRevolver: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::cylinder_turn(r);
BoltRevolver: 3, -21.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| guns::cylinder_shut(r);
DrawRevolver: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw(r, 1320.0, 0.26);
DryRevolver: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 1420.0);
// gestures: loud enough for whoever stands around, gone at 15 m (20 m from the camera)
EmoteCloth: 4, -24.0, 5.0, 20.0, 60, 0.0, 0.05, 0.0, 4, World, false, |r, _| emote_fx::sleeve(r);
EmotePat: 4, -21.0, 5.0, 20.0, 70, 0.0, 0.05, 0.0, 4, World, false, |r, _| emote_fx::pat(r);
EmoteThump: 4, -20.0, 5.0, 20.0, 74, 0.0, 0.05, 0.0, 4, World, false, |r, _| emote_fx::thump(r);
EmoteBreath: 3, -24.0, 5.0, 20.0, 64, 0.0, 0.04, 0.0, 3, World, false, |r, _| emote_fx::breath(r);
EmoteSigh: 3, -22.0, 5.0, 20.0, 66, 0.0, 0.04, 0.0, 3, World, false, |r, _| emote_fx::sigh(r);
EmoteBlow: 3, -23.0, 5.0, 20.0, 66, 0.0, 0.04, 0.0, 3, World, false, |r, _| emote_fx::blow(r);
EmoteSip: 3, -22.0, 5.0, 20.0, 66, 0.0, 0.04, 0.0, 3, World, false, |r, _| emote_fx::sip(r);
EmoteCough: 3, -19.5, 5.0, 20.0, 76, 0.0, 0.05, 0.0, 3, World, false, |r, _| emote_fx::cough(r);
EmoteSnap: 4, -20.0, 5.0, 20.0, 76, 0.0, 0.03, 0.0, 4, World, false, |r, _| emote_fx::snap(r);
EmoteStamp: 4, -19.0, 5.0, 20.0, 76, 0.0, 0.04, 0.0, 4, World, false, |r, _| emote_fx::stamp(r);
EmoteRope: 4, -22.0, 5.0, 20.0, 68, 0.0, 0.05, 0.0, 4, World, false, |r, _| emote_fx::rope(r);
EmoteDrip: 4, -23.0, 5.0, 20.0, 62, 0.0, 0.05, 0.0, 3, World, false, |r, _| emote_fx::drip(r);
// ---- places: beds, rooms, what runs, what happens now and then
BedTown: 1, -30.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_town(r);
BedRig: 1, -25.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_rig(r);
BedField: 1, -28.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_field(r);
BedLake: 1, -29.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_lake(r);
BedLarch: 1, -27.5, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_larch(r);
BedYard: 1, -28.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_yard(r);
BedPort: 1, -27.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_port(r);
BedHigh: 1, -26.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_high(r);
BedDam: 1, -29.0, 1.0, 9.0, 45, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::bed_dam(r);
RoomDuct: 1, -32.0, 1.0, 9.0, 44, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::room_duct(r);
RoomTimber: 1, -31.0, 1.0, 9.0, 44, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::room_timber(r);
RoomHall: 1, -29.0, 1.0, 9.0, 44, 0.0, 0.0, 0.0, 1, Ambience, true, |r, _| spot::room_hall(r);
LoopVent: 1, -29.0, 3.0, 26.0, 48, 0.02, 0.0, 0.0, 2, Ambience, true, |r, _| spot::vent(r);
LoopFlag: 1, -28.0, 5.0, 38.0, 48, 0.04, 0.0, 0.0, 2, Ambience, true, |r, _| spot::flag(r);
LoopSock: 1, -25.0, 7.0, 60.0, 50, 0.05, 0.0, 0.0, 1, Ambience, true, |r, _| spot::sock(r);
LoopHalyard: 1, -22.5, 7.0, 75.0, 50, 0.10, 0.0, 0.0, 1, Ambience, true, |r, _| spot::halyard(r);
LoopRadar: 1, -29.0, 6.0, 42.0, 48, 0.04, 0.0, 0.0, 1, Ambience, true, |r, _| spot::radar(r);
LoopWindpump: 1, -26.0, 7.0, 70.0, 50, 0.08, 0.0, 0.0, 2, Ambience, true, |r, _| spot::windpump(r);
LoopLegs: 1, -22.5, 7.0, 55.0, 50, 0.10, 0.0, 0.0, 2, Ambience, true, |r, _| spot::legs(r);
LoopPump: 1, -27.0, 4.0, 32.0, 48, 0.06, 0.0, 0.0, 1, Ambience, true, |r, _| spot::pump(r);
LoopClock: 1, -31.0, 1.6, 12.0, 46, 0.02, 0.0, 0.0, 2, Ambience, true, |r, _| spot::clock(r);
LoopSaw: 1, -24.0, 6.0, 55.0, 50, 0.08, 0.0, 0.0, 1, Ambience, true, |r, _| spot::saw(r);
LoopDust: 1, -26.0, 5.0, 40.0, 48, 0.04, 0.0, 0.0, 1, Ambience, true, |r, _| spot::dust(r);
LoopCable: 1, -26.5, 8.0, 80.0, 50, 0.08, 0.0, 0.0, 2, Ambience, true, |r, _| spot::cable(r);
LoopSpill: 1, -24.5, 14.0, 130.0, 50, 0.06, 0.0, 0.0, 2, Ambience, true, |r, _| spot::spill(r);
LoopMoored: 1, -28.0, 4.0, 30.0, 48, 0.04, 0.0, 0.0, 2, Ambience, true, |r, _| spot::moored(r);
LoopMill: 1, -23.0, 11.0, 90.0, 50, 0.08, 0.0, 0.0, 1, Ambience, true, |r, _| spot::mill(r);
LoopFridge: 1, -36.0, 1.5, 9.0, 44, 0.0, 0.0, 0.0, 2, Ambience, true, |r, _| spot::fridge(r);
TramBell: 3, -21.0, 12.0, 140.0, 58, 0.22, 0.01, 0.0, 1, Ambience, false, |r, _| spot::tram_bell(r);
Pigeon: 5, -25.0, 7.0, 55.0, 54, 0.10, 0.05, 0.0, 2, Ambience, false, |r, _| spot::pigeon(r);
PigeonOff: 3, -26.0, 6.0, 45.0, 54, 0.10, 0.05, 0.0, 1, Ambience, false, |r, _| spot::pigeon_off(r);
Steel: 4, -21.5, 12.0, 130.0, 56, 0.20, 0.06, 0.0, 1, Ambience, false, |r, _| spot::steel(r);
Chains: 5, -26.0, 7.0, 55.0, 54, 0.14, 0.05, 0.0, 1, Ambience, false, |r, _| spot::chains(r);
Wheel: 3, -23.0, 12.0, 110.0, 55, 0.14, 0.05, 0.0, 1, Ambience, false, |r, _| spot::wheel(r);
BreakerBay: 4, -21.5, 14.0, 85.0, 52, 0.06, 0.06, 0.0, 3, Ambience, false, |r, _| spot::breaker(r, 0.15);
BreakerSea: 5, -18.5, 16.0, 125.0, 52, 0.08, 0.06, 0.0, 3, Ambience, false, |r, _| spot::breaker(r, 1.0);
Loon: 4, -24.0, 22.0, 240.0, 56, 0.35, 0.04, 0.0, 1, Ambience, false, |r, _| spot::loon(r);
Rope: 4, -27.0, 5.0, 40.0, 52, 0.06, 0.06, 0.0, 1, Ambience, false, |r, _| spot::rope(r);
Trunk: 4, -24.5, 9.0, 75.0, 54, 0.12, 0.06, 0.0, 1, Ambience, false, |r, _| spot::trunk(r);
Pecker: 3, -24.0, 14.0, 130.0, 54, 0.25, 0.05, 0.0, 1, Ambience, false, |r, _| spot::pecker(r);
Hull: 4, -23.5, 8.0, 70.0, 55, 0.12, 0.06, 0.0, 1, Ambience, false, |r, _| spot::hull(r);
BoxBoom: 4, -22.0, 11.0, 110.0, 55, 0.20, 0.05, 0.0, 1, Ambience, false, |r, _| spot::boxboom(r);
Buoy: 3, -21.0, 24.0, 260.0, 55, 0.18, 0.02, 0.0, 1, Ambience, false, |r, _| spot::buoy(r);
Ice: 6, -22.0, 16.0, 170.0, 56, 0.28, 0.06, 0.0, 1, Ambience, false, |r, _| spot::ice(r);
Drowned: 2, -24.0, 26.0, 210.0, 56, 0.30, 0.01, 0.0, 1, Ambience, false, |r, _| spot::drowned(r);
Lamp: 4, -28.0, 5.0, 34.0, 52, 0.06, 0.04, 0.0, 1, Ambience, false, |r, _| spot::lamp(r);
Hen: 5, -25.5, 5.0, 42.0, 53, 0.05, 0.06, 0.0, 1, Ambience, false, |r, _| spot::hen(r);
Duck: 4, -24.5, 6.0, 55.0, 53, 0.06, 0.06, 0.0, 1, Ambience, false, |r, _| spot::duck(r);
LobbyPage:   3, -27.5, 1.0, 9.0, 250, 0.03, 0.01, 0.0, 1, Cue, false, |r, _| hall::page(r);
DiscJoinA:   1, -22.5, 1.0, 9.0, 255, 0.14, 0.0, 0.0, 1, Cue, false, |r, _| hall::join(r, 0);
DiscJoinB:   1, -22.5, 1.0, 9.0, 255, 0.14, 0.0, 0.0, 1, Cue, false, |r, _| hall::join(r, 1);
DiscJoinC:   1, -22.5, 1.0, 9.0, 255, 0.14, 0.0, 0.0, 1, Cue, false, |r, _| hall::join(r, 2);
DiscLeave:   1, -26.0, 1.0, 9.0, 250, 0.12, 0.0, 0.0, 1, Cue, false, |r, _| hall::leave(r);
DiscInvite:  2, -26.5, 1.0, 9.0, 250, 0.08, 0.0, 0.0, 1, Cue, false, |r, _| hall::invite(r);
ReadyOn:     1, -23.0, 1.0, 9.0, 255, 0.10, 0.0, 0.0, 2, Cue, false, |r, _| hall::ready(r);
ReadyOff:    1, -27.0, 1.0, 9.0, 250, 0.08, 0.0, 0.0, 2, Cue, false, |r, _| hall::unready(r);
LobbyPlay:   1, -18.5, 1.0, 9.0, 255, 0.16, 0.0, 0.35, 1, Cue, false, |r, _| hall::play(r);
Bought:      2, -20.5, 1.0, 9.0, 255, 0.12, 0.0, 0.3, 1, Cue, false, |r, _| hall::bought(r);
QuestClaim:  2, -21.5, 1.0, 9.0, 255, 0.12, 0.0, 0.25, 1, Cue, false, |r, _| hall::claim(r);
Wear:        4, -27.0, 1.0, 9.0, 250, 0.03, 0.02, 0.0, 1, Cue, false, |r, _| hall::wear(r);
RadioShoals:  1, -23.0, 3.0, 34.0, 200, 0.02, 0.0, 0.0, 3, Ambience, true, |_, _| crate::recordings::recorded(Sfx::RadioShoals).unwrap();
RadioNight:   1, -23.0, 3.0, 34.0, 200, 0.02, 0.0, 0.0, 3, Ambience, true, |_, _| crate::recordings::recorded(Sfx::RadioNight).unwrap();
RadioSalvage: 1, -23.0, 3.0, 34.0, 200, 0.02, 0.0, 0.0, 3, Ambience, true, |_, _| crate::recordings::recorded(Sfx::RadioSalvage).unwrap();
RadioKnob:    4, -29.0, 1.5, 12.0, 200, 0.0, 0.03, 0.0, 1, Ambience, false, |r, _| radio_knob(r);
PumpTuneA:  1, -23.0, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::pump_tune(r, 0);
PumpTuneB:  1, -23.0, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::pump_tune(r, 1);
PumpTuneC:  1, -23.0, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::pump_tune(r, 2);
PumpTuneD:  1, -23.0, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::pump_tune(r, 3);
BuoyTuneA:  1, -22.0, 5.0, 20.0, 110, 0.08, 0.0, 0.0, 2, World, false, |r, _| emote_fx::buoy_tune(r, 0);
BuoyTuneB:  1, -22.0, 5.0, 20.0, 110, 0.08, 0.0, 0.0, 2, World, false, |r, _| emote_fx::buoy_tune(r, 1);
BuoyTuneC:  1, -22.0, 5.0, 20.0, 110, 0.08, 0.0, 0.0, 2, World, false, |r, _| emote_fx::buoy_tune(r, 2);
PiperTuneA: 1, -21.5, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::piper_tune(r, 0);
PiperTuneB: 1, -21.5, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::piper_tune(r, 1);
PiperTuneC: 1, -21.5, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::piper_tune(r, 2);
PiperTuneD: 1, -21.5, 5.0, 20.0, 110, 0.06, 0.0, 0.0, 2, World, false, |r, _| emote_fx::piper_tune(r, 3);
LoopWagon:   1, -24.0, 9.0, 95.0, 150, 0.06, 0.0, 0.0, 2, World, true, |r, _| mover_fx::wagon(r);
LoopRope:    1, -29.0, 7.0, 60.0, 130, 0.05, 0.0, 0.0, 2, World, true, |r, _| mover_fx::rope(r);
WagonStart:  2, -20.0, 12.0, 120.0, 170, 0.15, 0.03, 0.0, 2, World, false, |r, _| mover_fx::wagon_start(r);
WagonStop:   2, -18.5, 14.0, 150.0, 170, 0.18, 0.03, 0.0, 2, World, false, |r, _| mover_fx::wagon_stop(r);
WagonBell:   2, -23.0, 10.0, 90.0, 165, 0.12, 0.01, 0.0, 1, World, false, |r, _| mover_fx::hand_bell(r);
TowerBell:   1, -16.0, 34.0, 520.0, 160, 0.30, 0.0, 0.0, 4, World, false, |r, _| mover_fx::tower_bell(r);
TankBell:    1, -20.0, 12.0, 150.0, 160, 0.24, 0.01, 0.0, 1, World, false, |r, _| mover_fx::tank_bell(r);
Rotor15: 1, -17.0, 9.0, 230.0, 168, 0.05, 0.0, 0.0, 4, World, true, |_, _| recorded(include_bytes!("../media/chopper.pcm"));
PlaneBuffet: 1, -15.5, 6.0, 60.0, 168, 0.05, 0.0, 0.0, 2, World, true, |r, _| vehicle::buffet(r);
BodyHit:     4, -19.0, 6.0, 60.0, 172, 0.10, 0.04, 0.1, 4, World, false, |r, _| vehicle::body_hit(r);
// ---- what the nine gliders are made of; levels against GliderOpen
GliderRibs:  2, -13.0, 5.0, 70.0, 170, 0.08, 0.03, 0.3, 4, World, false, |r, _| glide::ribs(r);
GliderMetal: 2, -13.0, 5.0, 70.0, 170, 0.08, 0.03, 0.3, 4, World, false, |r, _| glide::metal(r);
GliderTatters: 1, -16.5, 5.0, 60.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| glide::tatters(r);
GliderTiles: 1, -20.0, 5.0, 60.0, 150, 0.10, 0.03, 0.0, 3, World, false, |r, _| glide::tiles(r);
GliderBell:  1, -25.0, 5.0, 60.0, 150, 0.16, 0.01, 0.0, 2, World, false, |r, _| glide::bell_once(r);
GliderWheels: 1, -21.0, 5.0, 60.0, 150, 0.08, 0.02, 0.0, 3, World, false, |r, _| glide::wheels(r);
GliderPanes: 1, -23.0, 5.0, 60.0, 150, 0.12, 0.03, 0.0, 3, World, false, |r, _| glide::panes(r);
GliderChair: 1, -18.5, 5.0, 60.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| glide::chair(r);
GliderFrost: 1, -17.0, 5.0, 60.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| glide::frost(r);
GliderFan:   1, -18.0, 5.0, 60.0, 150, 0.08, 0.03, 0.0, 3, World, false, |r, _| glide::fan(r);
SpringsDown: 3, -16.0, 8.0, 40.0, 168, 0.10, 0.04, 0.1, 2, World, false, |r, _| vehicle::springs(r);
ShipGroan: 4, -21.5, 13.0, 110.0, 56, 0.24, 0.05, 0.0, 1, Ambience, false, |r, _| outpost::ship_groan(r);
HoldDrip: 5, -29.0, 4.0, 26.0, 52, 0.22, 0.05, 0.0, 2, Ambience, false, |r, _| outpost::hold_drip(r);
LoosePlate: 3, -25.0, 7.0, 60.0, 54, 0.12, 0.05, 0.0, 1, Ambience, false, |r, _| outpost::loose_plate(r);
LoopDish: 1, -23.5, 12.0, 95.0, 50, 0.06, 0.0, 0.0, 1, Ambience, true, |r, _| outpost::dish(r);
PumpStroke: 4, -22.5, 9.0, 70.0, 55, 0.22, 0.05, 0.0, 3, Ambience, false, |r, _| outpost::pump_stroke(r);
LoopRill: 1, -27.0, 7.0, 48.0, 48, 0.04, 0.0, 0.0, 2, Ambience, true, |r, _| outpost::rill(r);
LoopFlue: 1, -23.0, 6.0, 45.0, 50, 0.10, 0.0, 0.0, 2, Ambience, true, |r, _| outpost::flue(r);
LoopBees: 1, -31.0, 2.5, 13.0, 47, 0.0, 0.0, 0.0, 2, Ambience, true, |r, _| outpost::bees(r);
TinyBell: 2, -28.0, 4.0, 34.0, 53, 0.14, 0.01, 0.0, 1, Ambience, false, |r, _| outpost::tiny_bell(r);
LoopDrumFire: 1, -15.0, 4.0, 35.0, 108, 0.06, 0.0, 0.0, 3, World, true, |r, _| outpost::drum_fire(r);
SquallRead: 1, -25.0, 4.0, 20.0, 60, 0.12, 0.0, 0.0, 1, Cue, false, |r, _| outpost::squall_read(r);
// down and helped up: cues of the screen, then what others hear
DownCue: 1, -15.0, 1.0, 9.0, 255, 0.18, 0.0, 0.7, 1, Cue, false, |r, _| downs::down(r);
DownLand: 3, -22.0, 1.0, 9.0, 250, 0.08, 0.01, 0.0, 1, Cue, false, |r, _| downs::land(r);
StakeFall: 5, -22.0, 1.0, 9.0, 250, 0.08, 0.02, 0.0, 2, Cue, false, |r, _| downs::stake(r);
StakeLow: 1, -21.0, 1.0, 9.0, 250, 0.0, 0.0, 0.0, 1, Cue, false, |r, _| downs::low(r);
RingClose: 2, -19.0, 1.0, 9.0, 252, 0.14, 0.0, 0.2, 1, Cue, false, |r, _| downs::ring_closes(r);
RingBreak: 2, -30.0, 1.0, 9.0, 240, 0.0, 0.01, 0.0, 1, Cue, false, |r, _| downs::ring_breaks(r);
BackUp: 1, -15.5, 1.0, 9.0, 255, 0.18, 0.0, 0.5, 1, Cue, false, |r, _| downs::back_up(r);
DownHit: 2, -16.0, 1.0, 9.0, 250, 0.16, 0.0, 0.6, 1, Cue, false, |r, _| downs::hit_down(r);
MateDown: 1, -19.0, 1.0, 9.0, 252, 0.14, 0.0, 0.4, 1, Cue, false, |r, _| downs::mate_down(r);
DownDrop: 3, -17.5, 6.0, 90.0, 185, 0.12, 0.03, 0.2, 3, World, false, |r, _| downs::drops(r);
UpAgain: 2, -19.0, 6.0, 80.0, 180, 0.14, 0.02, 0.1, 2, World, false, |r, _| downs::stands(r);
LoopHelp: 1, -24.0, 5.0, 50.0, 170, 0.06, 0.0, 0.0, 3, World, true, |r, _| downs::helping(r);
Crawl: 5, -20.0, 6.0, 55.0, 150, 0.05, 0.05, 0.0, 4, World, false, |r, _| downs::crawl(r);
// the double-barrel shotgun, then the six-shot launcher with its charges
ShotDouble: 4, -9.3, 8.0, 230.0, 210, 0.09, 0.012, 1.0, 5, World, false, |r, _| guns::blast(r, &barrels::DOUBLE);
FarDouble: 4, -16.5, 55.0, 950.0, 155, 0.24, 0.03, 0.1, 5, World, false, |r, _| guns::away(r, 38.0, 300.0, 0.075, 0.5);
OpenDouble: 3, -23.0, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| barrels::open(r);
LoadDouble: 3, -23.0, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| barrels::load(r);
ShutDouble: 3, -20.5, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| barrels::shut(r);
DrawDouble: 3, -25.0, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw(r, 640.0, 0.32);
DryDouble: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 860.0);
ShotLobber: 5, -13.5, 7.0, 170.0, 200, 0.14, 0.015, 0.6, 5, World, false, |r, _| barrels::lob(r);
FarLobber: 4, -20.0, 40.0, 520.0, 150, 0.26, 0.03, 0.0, 4, World, false, |r, _| guns::away(r, 105.0, 260.0, 0.050, 0.25);
OpenLobber: 3, -23.0, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| barrels::drum_out(r);
LoadLobber: 5, -23.0, 3.0, 34.0, 130, 0.10, 0.03, 0.0, 3, World, false, |r, _| barrels::drum_load(r);
ShutLobber: 3, -21.0, 3.0, 37.0, 130, 0.09, 0.02, 0.0, 2, World, false, |r, _| barrels::drum_in(r);
DrawLobber: 3, -24.5, 2.5, 24.0, 90, 0.08, 0.03, 0.0, 2, World, false, |r, _| guns::draw(r, 520.0, 0.48);
DryLobber: 3, -24.0, 3.0, 25.0, 140, 0.06, 0.02, 0.0, 2, World, false, |r, _| guns::dry(r, 640.0);
ChargeGround: 4, -20.0, 5.0, 48.0, 185, 0.06, 0.05, 0.0, 4, World, false, |r, _| barrels::bounce(r, barrels::On::Ground);
ChargeStone: 4, -19.0, 5.0, 48.0, 185, 0.10, 0.05, 0.0, 4, World, false, |r, _| barrels::bounce(r, barrels::On::Stone);
ChargeWood: 4, -19.0, 5.0, 48.0, 185, 0.12, 0.05, 0.0, 4, World, false, |r, _| barrels::bounce(r, barrels::On::Wood);
ChargeMetal: 4, -19.0, 5.0, 52.0, 185, 0.14, 0.05, 0.0, 4, World, false, |r, _| barrels::bounce(r, barrels::On::Metal);
ChargeBurst: 4, -9.8, 10.0, 280.0, 240, 0.26, 0.03, 0.9, 5, World, false, |r, _| barrels::burst(r);
// New rows go here, at the end: the number of a row seeds its sound, so a row in the middle changes every sound after it.
}
#[path = "sfx_places.rs"] mod spot;
#[path = "sfx_outposts.rs"] mod outpost;
#[path = "sfx_lobby.rs"] mod hall;
#[path = "sfx_door.rs"] mod door;
#[path = "sfx_recap.rs"] mod recap;
#[path = "sfx_rooms.rs"] mod rooms;
#[path = "sfx_fish.rs"] mod fish;
#[path = "sfx_tree.rs"] mod tree;
#[path = "sfx_guns.rs"] mod guns;
#[path = "sfx_barrels.rs"] mod barrels;
#[path = "sfx_roof.rs"] mod roof;
#[path = "sfx_gadget.rs"] mod gadget;
#[path = "sfx_mover.rs"] mod mover_fx;
#[path = "sfx_body.rs"] mod body_fx;
#[path = "sfx_emote.rs"] mod emote_fx;
#[path = "sfx_dig.rs"] mod dig;
#[path = "sfx_down.rs"] mod downs;
#[path = "sfx_sandbox.rs"] mod sandbox;
#[path = "sfx_water.rs"] mod water;
#[path = "sfx_glider.rs"] mod glide;
#[path = "sfx_vehicle.rs"] mod vehicle;
/// Exhaust pulses per second in the low and high engine loops at rate 1, in `VehicleKind` order.
pub const VEHICLE_HZ: [[f32; 2]; pal_core::VehicleKind::ALL.len()] = vehicle::HZ;

// ---------------------------------------------------------------- guns

fn click(r: &mut Rng, hz: f32, ms: f32) -> S { S::noise(ms * 0.006, r).hp(hz).dec(0.00005, ms * 0.001) }
/// Outdoor report tail: decaying air plus slap-backs from hills and houses.
fn tail(r: &mut Rng, len: f32, f: f32, tau: f32, low: f32) -> S {
    let wash = S::pink(len, r).hp(120.0).vlp(0.7, |t| 260.0 + f * (-t / (tau * 1.2)).exp()).hold(0.012, 0.02, tau);
    let rumble = S::noise(len, r).lp4(150.0).hold(0.02, 0.03, tau * 1.25);
    let mut s = S::zero(len).mix(wash, 1.0, 0.0).mix(rumble, 0.55 * low, 0.0);
    for (i, at) in [0.085, 0.155, 0.27, 0.41].iter().enumerate() {
        let at = at * r.range(0.85, 1.15) * (0.7 + tau * 1.6); if at > len * 0.6 { break }
        let e = S::noise(0.26, r).hp(180.0).lp(f * (0.75 - 0.14 * i as f32)).dec(0.006, 0.030 + 0.012 * i as f32);
        s = s.mix(e, 0.55 * 0.62f32.powi(i as i32), at);
    }
    s.cut(len).finish(len * 0.4)
}
fn whiz(r: &mut Rng, v: usize) -> S {
    let l = 0.26; let f = [2100.0, 2700.0, 1750.0, 3200.0, 2400.0][v % 5]; let c = 0.085;
    let snap = S::noise(0.03, r).hp(2200.0).dec(0.0001, 0.003);
    let drop = move |t: f32| f * (1.0 - 0.42 * smooth(c - 0.03, c + 0.05, t));
    let air = S::noise(l, r).vbp(5.0, drop).swell(c, 0.022, 0.050);
    let hiss = S::noise(l, r).hp(4000.0).swell(c, 0.012, 0.028);
    S::zero(l).mix(air, 1.0, 0.0).mix(hiss, 0.3, 0.0).mix(snap, 0.6, c - 0.004).finish(0.06)
}
fn hull(r: &mut Rng, _: usize) -> S {
    let f = r.range(820.0, 1050.0); let mut s = S::zero(0.4); let mut t = 0.0; let mut dt = r.range(0.09, 0.12); let mut g = 1.0;
    for _ in 0..4 { s = s.mix(body(0.1, r, f, &[(1.0, 1.0, 0.012), (2.2, 0.6, 0.008), (4.6, 0.4, 0.007)], 0.06).mix(click(r, 2000.0, 1.0), 0.4, 0.0), g, t); t += dt; dt *= 0.6; g *= 0.55; }
    s.finish(0.08)
}
// ---------------------------------------------------------------- mechanisms
/// small steel part striking another: k scales pitch
fn clack(r: &mut Rng, k: f32, ring: f32) -> S {
    let m = body(0.14, r, 620.0 * k, &[(1.0, 1.0, 0.010), (1.83, 0.9, 0.012 * ring), (2.91, 0.8, 0.014 * ring), (4.37, 0.6, 0.011 * ring), (6.2, 0.4, 0.008 * ring), (8.9, 0.22, 0.006 * ring)], 0.05);
    S::zero(0.14).mix(m, 1.0, 0.0).mix(S::noise(0.03, r).bp(2600.0 * k, 0.6).dec(0.0002, 0.0035), 0.8, 0.0).mix(sine(0.05, |_| 170.0 * k).dec(0.0005, 0.010), 0.5, 0.0)
}
fn slide(r: &mut Rng, secs: f32, f0: f32, f1: f32) -> S {
    // ratchety scrape: noise band with fine amplitude teeth
    let rate = r.range(170.0, 220.0);
    S::noise(secs, r).vbp(1.4, move |t| f0 + (f1 - f0) * t / secs).map(move |t, x| { let u = t / secs; x * (std::f32::consts::PI * u).sin().max(0.0).powf(0.7) * (0.62 + 0.38 * (TAU * rate * t).sin()) })
}
fn cloth(r: &mut Rng, secs: f32, f: f32) -> S { let w = r.range(24.0, 38.0); let p = r.f() * TAU; S::pink(secs, r).hp(300.0).lp(f).map(move |t, x| { let u = t / secs; x * (std::f32::consts::PI * u).sin().max(0.0) * (0.65 + 0.35 * (TAU * w * t + p).sin()) }) }
fn swap_soft(r: &mut Rng) -> S { S::zero(0.24).mix(cloth(r, 0.2, 3800.0), 1.0, 0.0).mix(sine(0.06, |_| 190.0).dec(0.002, 0.014), 0.35, 0.09).finish(0.07) }
/// taking a tool in hand: contact at once, then cloth, then it settles. `kind` 1 = loose shells rattle, 2 = steel head rings
fn draw(r: &mut Rng, k: f32, settle: f32, kind: u8) -> S {
    let mut s = S::zero(settle + 0.2).mix(clack(r, 1.3 * k, 0.6), 0.45, 0.0).mix(cloth(r, settle + 0.06, 2400.0 + 900.0 * k), 0.8, 0.0).mix(clack(r, k, 0.9), 0.7, settle).mix(sine(0.08, |_| 180.0 * k).dec(0.001, 0.016), 0.35, settle);
    if kind == 1 { for i in 0..3 { let q = r.range(1.8, 2.4); s = s.mix(clack(r, q, 0.5), 0.22, settle * 0.4 + 0.035 * i as f32) } }
    if kind == 2 { s = s.mix(body(0.3, r, 1480.0, &[(1.0, 1.0, 0.05), (1.58, 0.6, 0.035), (2.6, 0.3, 0.02)], 0.02), 0.25, 0.01) }
    s.finish(0.08)
}
fn paper(r: &mut Rng, secs: f32, n: usize) -> S { let a = bits(r, secs, n, 1600.0, 6500.0, 3.0); S::zero(secs + 0.03).mix(a, 1.0, 0.0).mix(S::noise(secs, r).bp(3000.0, 0.7).swell(secs * 0.4, secs * 0.25, secs * 0.3), 0.5, 0.0) }
fn draw_plan(r: &mut Rng) -> S { S::zero(0.3).mix(paper(r, 0.16, 26), 1.0, 0.0).mix(wood(r, 587.3, 0.1, 0.5), 0.5, 0.0).mix(clack(r, 1.9, 0.6), 0.45, 0.13).finish(0.06) }
fn rustle_turn(r: &mut Rng) -> S { let f = r.range(2600.0, 3600.0); S::zero(0.24).mix(cloth(r, 0.2, f), 1.0, 0.0).finish(0.06) }
fn swing(r: &mut Rng) -> S {
    let l = 0.34; let k = r.range(0.92, 1.08); let c = 0.13;
    let lo = S::noise(l, r).vbp(1.6, move |t| k * (260.0 + 720.0 * (-((t - c) / 0.06).powi(2)).exp())).swell(c, 0.055, 0.060);
    let hi = S::noise(l, r).vbp(2.2, move |t| k * (900.0 + 2100.0 * (-((t - c) / 0.05).powi(2)).exp())).swell(c + 0.006, 0.038, 0.042);
    S::zero(l).mix(lo, 1.0, 0.0).mix(hi, 0.42, 0.0).finish(0.08)
}
fn throw(r: &mut Rng) -> S { S::zero(0.4).mix(swing(r), 1.0, 0.03).mix(cloth(r, 0.16, 2800.0), 0.35, 0.0).mix(body(0.1, r, 2900.0, &[(1.0, 1.0, 0.02), (1.6, 0.6, 0.012)], 0.03), 0.22, 0.0).finish(0.1) }

// ---------------------------------------------------------------- impacts
/// soft low contact: a short falling knock inside band-limited noise, so it never sounds like a tuned drum
fn thud(f: f32, tau: f32, l: f32) -> S {
    let mut r = Rng::new(f.to_bits() as u64); let l = l.max(tau * 5.0);
    S::zero(l).mix(sine(l, move |t| f * (0.88 + 0.12 * (-t / 0.03).exp() + 1.1 * (-t / 0.008).exp())).dec(0.0006, tau * 0.6).drive(1.4), 0.75, 0.0).mix(S::noise(l, &mut r).lp4(f * 2.6).hp(f * 0.6).dec(0.001, tau * 0.9), 0.85, 0.0)
}
fn bits(r: &mut Rng, secs: f32, n: usize, lo: f32, hi: f32, ms: f32) -> S { grains(secs, r, n, 1.8, move |r, _| { let f = r.range(lo.ln(), hi.ln()).exp(); let t = ms * 0.001 * r.range(0.5, 1.5); S::noise(t * 6.0, r).bp(f, 3.0).dec(0.0003, t) }) }
fn chips(r: &mut Rng, secs: f32, n: usize, lo: f32, hi: f32) -> S { grains(secs, r, n, 1.7, move |r, _| { let f = r.range(lo.ln(), hi.ln()).exp(); body(0.05, r, f, &[(1.0, 1.0, 0.007), (1.72, 0.7, 0.004), (2.6, 0.5, 0.003)], 0.08) }) }
fn imp_soft(r: &mut Rng, f: f32, bright: f32, n: usize) -> S {
    S::zero(0.32).mix(thud(f * r.range(0.9, 1.1), 0.026, 0.2), 1.0, 0.0).mix(S::noise(0.2, r).lp(bright).hp(180.0).dec(0.0006, 0.020), 0.9, 0.0).mix(bits(r, 0.24, n, bright * 0.6, bright * 2.0, 3.0), 0.35, 0.02).finish(0.1)
}
fn imp_snow(r: &mut Rng, _: usize) -> S { S::zero(0.28).mix(thud(120.0, 0.030, 0.2), 0.8, 0.0).mix(S::noise(0.2, r).bp(900.0, 0.7).dec(0.003, 0.030), 1.0, 0.0).mix(bits(r, 0.2, 30, 2000.0, 6500.0, 2.0), 0.3, 0.01).finish(0.1) }
fn imp_stone(r: &mut Rng, k: f32, low: f32) -> S {
    let m = body(0.2, r, 980.0 * k, &[(1.0, 1.0, 0.012), (1.77, 0.9, 0.010), (2.93, 0.7, 0.008), (4.6, 0.5, 0.005)], 0.08);
    S::zero(0.36).mix(click(r, 1500.0, 1.5), 0.8, 0.0).mix(m, 0.7, 0.0).mix(thud(150.0 * k, 0.022, 0.15), low + 0.25, 0.0).mix(S::noise(0.12, r).bp(2600.0 * k, 0.5).dec(0.0003, 0.012), 0.7, 0.0).mix(chips(r, 0.30, 11, 1900.0 * k, 6500.0 * k), 0.42, 0.018).finish(0.1)
}
fn wood(r: &mut Rng, f: f32, l: f32, k: f32) -> S { body(l, r, f, &[(1.0, 1.0, 0.040 * k), (2.31, 0.75, 0.027 * k), (3.87, 0.5, 0.017 * k), (5.63, 0.34, 0.011 * k), (8.2, 0.2, 0.007 * k)], 0.05) }
fn imp_wood(r: &mut Rng) -> S { let f = r.range(250.0, 330.0); S::zero(0.3).mix(wood(r, f, 0.2, 0.8), 1.0, 0.0).mix(S::noise(0.1, r).bp(1900.0, 0.6).dec(0.0003, 0.007), 0.75, 0.0).mix(bits(r, 0.2, 9, 1200.0, 4200.0, 3.0), 0.3, 0.012).finish(0.08) }
const PLATE: [(f32, f32, f32); 8] = [(1.0, 0.7, 0.16), (1.52, 1.0, 0.13), (2.17, 0.85, 0.11), (2.83, 0.6, 0.08), (3.77, 0.55, 0.07), (4.91, 0.4, 0.05), (6.7, 0.3, 0.035), (9.1, 0.2, 0.02)];
fn imp_metal(r: &mut Rng) -> S { let f = r.range(520.0, 760.0); S::zero(0.55).mix(body(0.55, r, f, &PLATE, 0.05), 1.0, 0.0).mix(click(r, 2600.0, 1.2), 0.8, 0.0).mix(thud(190.0, 0.014, 0.1), 0.35, 0.0).finish(0.2) }
fn glass(r: &mut Rng, secs: f32, n: usize) -> S {
    let hit = S::noise(0.12, r).hp(2200.0).dec(0.0002, 0.016);
    let sh = grains(secs * 0.8, r, n, 2.0, |r, _| { let f = r.range(2300f32.ln(), 9500f32.ln()).exp(); let t = r.range(0.016, 0.07); modal(t * 6.0, &[(f, 1.0, t), (f * 1.58, 0.6, t * 0.6), (f * 2.41, 0.3, t * 0.4)]) });
    S::zero(secs).mix(hit, 0.9, 0.0).mix(sh, 1.0, 0.004).mix(thud(320.0, 0.012, 0.1), 0.35, 0.0).finish(secs * 0.3)
}
fn rustle(r: &mut Rng, secs: f32, n: usize) -> S { S::zero(secs).mix(bits(r, secs * 0.85, n * 3, 1800.0, 7000.0, 5.0), 1.0, 0.0).mix(S::noise(secs, r).bp(3200.0, 0.6).swell(secs * 0.2, secs * 0.12, secs * 0.3), 0.6, 0.0).finish(secs * 0.4) }
fn imp_fabric(r: &mut Rng, _: usize) -> S { S::zero(0.2).mix(S::noise(0.15, r).lp(1300.0).hp(140.0).dec(0.001, 0.018), 1.0, 0.0).mix(thud(130.0, 0.016, 0.1), 0.7, 0.0).finish(0.07) }
fn splash(r: &mut Rng, secs: f32, big: f32) -> S {
    let slap = S::noise(0.2, r).bp(900.0, 0.5).dec(0.001, 0.028 + 0.02 * big);
    let spray = S::noise(secs, r).vbp(0.6, |t| 2400.0 + 2600.0 * (t / secs)).swell(0.05, 0.03, secs * 0.32);
    let blub = grains(secs * 0.8, r, 6 + (8.0 * big) as usize, 1.3, |r, _| { let f = r.range(420.0, 1300.0); let t = r.range(0.010, 0.028); sine(t * 6.0, move |x| f * (1.0 + 0.9 * x / (t * 4.0))).dec(0.002, t) });
    S::zero(secs).mix(slap, 0.9, 0.0).mix(spray, 0.62, 0.0).mix(blub, 0.55, 0.02).mix(thud(110.0, 0.03, 0.15), 0.5 * big, 0.0).finish(secs * 0.35)
}
fn imp_flesh(r: &mut Rng, _: usize) -> S { S::zero(0.18).mix(thud(r.range(150.0, 180.0), 0.022, 0.15), 1.0, 0.0).mix(S::noise(0.1, r).bp(720.0, 0.7).dec(0.0008, 0.014), 0.8, 0.0).mix(click(r, 1800.0, 1.5), 0.2, 0.0).finish(0.06) }
/// charge-cell energy skin: two beating glassy partials with a fast downward bend
fn zing(r: &mut Rng, f: f32, bend: f32, tau: f32, l: f32) -> S {
    let d = r.range(1.006, 1.012);
    let a = sine(l, move |t| f * (1.0 + bend * (-t / 0.012).exp())); let b = sine(l, move |t| f * 1.504 * d * (1.0 + bend * (-t / 0.010).exp())); let c = sine(l, move |t| f * 2.31 * (1.0 + bend * (-t / 0.008).exp()));
    let mut s = S::zero(l); s.add(&a, 0.6, 0.0); s.add(&b, 0.45, 0.0); s.add(&c, 0.22, 0.0); s.dec(0.0006, tau)
}
fn imp_shield(r: &mut Rng, _: usize) -> S { let f = r.range(1080.0, 1220.0); S::zero(0.26).mix(zing(r, f, 0.5, 0.035, 0.25), 1.0, 0.0).mix(S::noise(0.05, r).hp(3500.0).dec(0.0003, 0.008), 0.5, 0.0).finish(0.08) }

// ---------------------------------------------------------------- harvesting & building
fn harvest_wood(r: &mut Rng) -> S {
    let f = r.range(168.0, 190.0);
    S::zero(0.42).mix(wood(r, f, 0.32, 1.25), 1.0, 0.0).mix(thud(92.0, 0.040, 0.2), 0.75, 0.0).mix(S::noise(0.08, r).bp(1500.0, 0.6).dec(0.0003, 0.008), 0.7, 0.0)
        .mix(wood(r, f * 2.9, 0.15, 0.6), 0.35, 0.003).mix(bits(r, 0.26, 12, 1100.0, 4000.0, 4.0), 0.26, 0.03).drive(1.4).finish(0.12)
}
fn harvest_stone(r: &mut Rng) -> S {
    let f = r.range(1150.0, 1350.0);
    let pick = body(0.24, r, f, &[(1.0, 1.0, 0.030), (1.69, 0.8, 0.024), (2.72, 0.7, 0.016), (4.1, 0.45, 0.010)], 0.05);
    S::zero(0.48).mix(pick, 0.85, 0.0).mix(click(r, 1800.0, 1.6), 0.8, 0.0).mix(thud(118.0, 0.036, 0.2), 0.9, 0.0).mix(S::noise(0.1, r).bp(1900.0, 0.5).dec(0.0003, 0.014), 0.7, 0.0)
        .mix(chips(r, 0.36, 16, 1500.0, 5600.0), 0.42, 0.03).drive(1.4).finish(0.14)
}
fn harvest_metal(r: &mut Rng) -> S {
    let f = r.range(330.0, 385.0);
    S::zero(0.75).mix(body(0.75, r, f, &PLATE, 0.04), 1.0, 0.0).mix(click(r, 2400.0, 1.4), 0.7, 0.0).mix(thud(105.0, 0.034, 0.2), 0.7, 0.0).mix(S::noise(0.08, r).bp(3000.0, 0.6).dec(0.0003, 0.010), 0.5, 0.0).drive(1.4).finish(0.3)
}
/// weak-point chime at C5: replayed faster to climb the ladder
fn weak(tab: &[(f32, f32, f32)], air: f32) -> S {
    let m: Vec<_> = tab.iter().map(|&(k, a, t)| (523.25 * k, a, t)).collect(); let mut r = Rng::new(77);
    S::zero(0.6).mix(modal(0.6, &m), 1.0, 0.0).mix(click(&mut r, 3500.0, 1.0), 0.3 * air, 0.0).finish(0.2)
}
fn creak(r: &mut Rng, secs: f32, f0: f32, f1: f32) -> S {
    // stick-slip: irregular pulse train through wood resonances
    let mut p = 0.0f32; let mut next = 1.0; let mut v = vec![0.0; ns(secs)]; let n = v.len() as f32;
    for (i, x) in v.iter_mut().enumerate() { let u = i as f32 / n; p += (f0 + (f1 - f0) * u) / SR; if p >= next { *x = r.range(0.5, 1.0); next = p + r.range(0.6, 1.5) } }
    let s = S(v); let mut o = S::zero(secs); for (f, q, g) in [(420.0, 9.0, 1.0), (890.0, 11.0, 0.8), (1650.0, 10.0, 0.5), (2900.0, 6.0, 0.35)] { o.add(&s.clone().bp(f * r.range(0.93, 1.07), q), g, 0.0) }
    o.map(|t, x| x * (std::f32::consts::PI * (t / secs)).sin().max(0.0).sqrt())
}
fn snaps(r: &mut Rng, secs: f32, n: usize, f: f32) -> S { grains(secs, r, n, 1.5, move |r, _| { let k = r.range(0.7, 1.7); wood(r, f * k, 0.12, 0.5).mix(S::noise(0.03, r).hp(1500.0).dec(0.0001, 0.003), 0.9, 0.0) }) }
fn break_wood(r: &mut Rng) -> S {
    S::zero(0.85).mix(thud(80.0, 0.070, 0.4), 0.9, 0.0).mix(snaps(r, 0.12, 6, 300.0), 1.0, 0.0).mix(S::noise(0.2, r).lp(2600.0).hp(150.0).dec(0.0006, 0.045), 0.8, 0.0)
        .mix(snaps(r, 0.55, 13, 380.0), 0.62, 0.07).mix(bits(r, 0.6, 26, 900.0, 4500.0, 5.0), 0.28, 0.08).drive(1.6).finish(0.3)
}
fn break_tree(r: &mut Rng) -> S {
    S::zero(1.45).mix(snaps(r, 0.10, 5, 240.0), 1.0, 0.0).mix(creak(r, 0.42, 42.0, 120.0), 0.6, 0.02).mix(snaps(r, 0.3, 7, 330.0), 0.7, 0.24)
        .mix(rustle(r, 0.9, 34).map(|t, x| x * smooth(0.0, 0.25, t)), 0.62, 0.36).mix(thud(62.0, 0.11, 0.5), 1.0, 0.68).mix(S::noise(0.4, r).lp(900.0).hp(80.0).dec(0.002, 0.07), 0.62, 0.68).drive(1.5).finish(0.45)
}
fn break_stone(r: &mut Rng) -> S {
    let rub = grains(0.75, r, 24, 1.4, |r, u| { let f = r.range(260.0, 900.0); body(0.09, r, f, &[(1.0, 1.0, 0.012), (1.6, 0.9, 0.010), (2.7, 0.7, 0.007), (4.4, 0.4, 0.004)], 0.1).g(1.0 - 0.3 * u) });
    S::zero(1.05).mix(thud(66.0, 0.080, 0.4), 1.0, 0.0).mix(S::noise(0.3, r).lp(2100.0).hp(100.0).dec(0.0008, 0.055), 0.95, 0.0).mix(imp_stone(r, 0.6, 0.6), 0.8, 0.0)
        .mix(rub, 0.8, 0.05).mix(chips(r, 0.7, 26, 1200.0, 5200.0), 0.34, 0.08).mix(S::pink(0.9, r).lp(1100.0).swell(0.12, 0.08, 0.3), 0.25, 0.0).drive(1.6).finish(0.4)
}
fn break_metal(r: &mut Rng) -> S {
    let f = r.range(190.0, 230.0);
    let sheet = body(1.2, r, f, &[(1.0, 0.8, 0.24), (1.41, 1.0, 0.22), (1.93, 0.9, 0.18), (2.67, 0.8, 0.15), (3.31, 0.7, 0.12), (4.7, 0.5, 0.09), (6.3, 0.35, 0.06), (8.8, 0.22, 0.04)], 0.06);
    let clat = grains(0.7, r, 8, 1.3, |r, _| { let f = r.range(420.0, 1300.0); body(0.3, r, f, &PLATE, 0.06) });
    S::zero(1.25).mix(sheet, 1.0, 0.0).mix(thud(74.0, 0.060, 0.3), 0.9, 0.0).mix(S::noise(0.2, r).hp(400.0).lp(5000.0).dec(0.0005, 0.030), 0.8, 0.0).mix(clat, 0.6, 0.07).drive(1.6).finish(0.45)
}
/// building pieces assemble: quick double contact, second firmer than the first
fn place_wood(r: &mut Rng) -> S {
    let f = r.range(205.0, 235.0);
    S::zero(0.46).mix(wood(r, f * 1.5, 0.12, 0.6), 0.6, 0.0).mix(wood(r, f, 0.24, 1.0), 1.0, 0.052).mix(thud(105.0, 0.028, 0.15), 0.7, 0.052).mix(S::noise(0.05, r).bp(2100.0, 0.7).dec(0.0003, 0.005), 0.55, 0.052).mix(cloth(r, 0.08, 4200.0), 0.25, 0.0).drive(1.3).mix(creak(r, 0.16, 210.0, 170.0), 0.10, 0.12).mix(bits(r, 0.22, 7, 700.0, 2200.0, 3.0), 0.13, 0.13).finish(0.14)
}
fn place_brick(r: &mut Rng) -> S {
    let k = r.range(0.92, 1.08); let b = |r: &mut Rng, k: f32| body(0.12, r, 540.0 * k, &[(1.0, 1.0, 0.014), (1.63, 0.9, 0.012), (2.6, 0.7, 0.009), (4.2, 0.4, 0.006)], 0.06);
    S::zero(0.5).mix(b(r, 1.25 * k), 0.6, 0.0).mix(b(r, k), 1.0, 0.055).mix(thud(98.0, 0.032, 0.15), 0.85, 0.055).mix(S::noise(0.2, r).bp(1700.0, 0.5).dec(0.002, 0.030), 0.5, 0.055).mix(chips(r, 0.2, 7, 1600.0, 4200.0), 0.22, 0.09).drive(1.3).mix(slide(r, 0.18, 1900.0, 1100.0), 0.10, 0.14).mix(chips(r, 0.24, 6, 1200.0, 3200.0), 0.10, 0.18).finish(0.16)
}
fn place_metal(r: &mut Rng) -> S {
    let f = r.range(365.0, 480.0); let k = r.range(1.1, 1.5);
    S::zero(0.55).mix(clack(r, k, 1.0), 0.6, 0.0).mix(body(0.48, r, f, &PLATE, 0.04).map(|t, x| x * (-t / 0.11).exp()), 1.0, 0.055).mix(thud(112.0, 0.026, 0.15), 0.7, 0.055).mix(click(r, 2600.0, 1.0), 0.5, 0.055).drive(1.3).mix(clack(r, 1.7, 0.6), 0.12, 0.19).finish(0.2)
}
fn blip(f: f32, tau: f32, h: f32) -> S { modal(tau * 7.0, &[(f, 1.0, tau), (f * 2.0, h, tau * 0.6), (f * 3.0, h * 0.4, tau * 0.4)]) }
fn edit_start(r: &mut Rng) -> S { S::zero(0.26).mix(slide(r, 0.10, 1400.0, 3600.0), 0.5, 0.0).mix(blip(587.3, 0.03, 0.4), 0.6, 0.02).mix(blip(880.0, 0.04, 0.4), 0.8, 0.075).finish(0.08) }
fn edit_tick(r: &mut Rng) -> S { S::zero(0.09).mix(blip(1174.7, 0.012, 0.5), 1.0, 0.0).mix(click(r, 3000.0, 0.7), 0.5, 0.0).finish(0.03) }
fn edit_confirm(r: &mut Rng) -> S { S::zero(0.36).mix(swing(r).cut(0.25), 0.55, 0.0).mix(clack(r, 0.9, 1.0), 1.0, 0.006).mix(wood(r, 260.0, 0.2, 0.8), 0.7, 0.006).mix(blip(880.0, 0.045, 0.3), 0.32, 0.009).mix(blip(1174.7, 0.05, 0.3), 0.32, 0.046).finish(0.12) }
fn denied(r: &mut Rng) -> S { let t = |f: f32| osc(0.09, W::Tri, 0.0, move |_| f).dec(0.003, 0.028); S::zero(0.24).mix(t(196.0), 1.0, 0.0).mix(t(174.6), 1.0, 0.085).mix(wood(r, 240.0, 0.1, 0.5), 0.6, 0.0).mix(wood(r, 210.0, 0.1, 0.5), 0.6, 0.085).lp(2600.0).finish(0.06) }

// ---------------------------------------------------------------- combat cues (heard dry, by the local player only)
/// The reward voice: one small struck bell, steel over glass, always tuned to the D major of the score. Everything good that happens uses it.
fn bell(f: f32, t: f32, b: f32) -> S { modal(t * 7.0, &[(f, 1.0, t), (f * 2.0, 0.42 * b, t * 0.6), (f * 3.01, 0.30 * b, t * 0.35), (f * 5.43, 0.14 * b, t * 0.18)]) }
const D4: f32 = 62.0; const A4: f32 = 69.0; const D5: f32 = 74.0; const FS5: f32 = 78.0; const A5: f32 = 81.0; const D6: f32 = 86.0; const FS6: f32 = 90.0; const A6: f32 = 93.0; const D7: f32 = 98.0;
/// always the same pitch, so it means the same thing; what it is struck with and the note that rings after it change
fn hit_body(r: &mut Rng) -> S { let (c, b, l) = (r.range(2400.0, 5000.0), r.range(0.6, 1.6), r.range(280.0, 400.0)); let after = [D6, A5, A6, FS6][r.below(4)]; let (g, h) = (r.range(0.6, 1.1), r.range(0.25, 0.6)); S::zero(0.24).mix(bell(NOTE(D6), 0.016, b), 0.95, 0.0).mix(S::noise(0.03, r).bp(c, 0.8).dec(0.0001, 0.0028), g, 0.0).mix(thud(l, 0.010, 0.05), h, 0.0).mix(bell(NOTE(after), 0.060, 0.6), 0.17, 0.006).finish(0.06) }
fn hit_head(r: &mut Rng) -> S {
    // the same tick, answered an octave up
    let (c, g, l) = (r.range(3200.0, 6000.0), r.range(1.1, 1.6), r.range(210.0, 290.0)); let after = [A6, FS6, D6, A5][r.below(4)]; let k = r.range(0.16, 0.30);
    S::zero(0.5).mix(S::noise(0.03, r).bp(c, 0.7).dec(0.0001, 0.003), g, 0.0).mix(bell(NOTE(D6), 0.026, 1.0), 1.0, 0.0).mix(bell(NOTE(after), 0.085, 0.6), k, 0.062).mix(bell(NOTE(D7), 0.075, 0.8), 1.0, 0.030).mix(bell(NOTE(D7) * 1.004, 0.09, 0.3), 0.4, 0.030).mix(thud(l, 0.018, 0.08), 0.6, 0.0).finish(0.14)
}
fn hit_shield(r: &mut Rng) -> S { let f = NOTE(A6); S::zero(0.28).mix(bell(f, 0.022, 0.5), 0.8, 0.0).mix(bell(f * r.range(1.008, 1.013), 0.026, 0.8), 0.6, 0.0).mix(S::noise(0.03, r).hp(4500.0).dec(0.0001, 0.003), 0.6, 0.0).mix(thud(410.0, 0.008, 0.05), 0.3, 0.0).mix({ let a = [A6, FS6, D6][r.below(3)]; bell(NOTE(a) * 1.003, 0.075, 0.7) }, 0.20, 0.006).finish(0.06) }
/// a crack, then the bell in pieces: falling through D major when it was theirs, a dark D minor when it was yours
fn shield_break(r: &mut Rng, k: f32) -> S {
    let mine = k < 1.0; let mut s = S::zero(0.95).mix(S::noise(0.2, r).hp(if mine { 600.0 } else { 1200.0 }).dec(0.0001, 0.020).drive(2.0), 1.0, 0.0).mix(glass(r, 0.7, 34), 0.6, 0.02).mix(thud(if mine { 82.0 } else { 118.0 }, 0.055, 0.3), if mine { 1.1 } else { 0.7 }, 0.0);
    let seq: &[f32] = if mine { &[A5, D5 + 3.0, D5, A4, D4] } else { &[D7, A6, FS6, D6, A5] };
    for (i, m) in seq.iter().enumerate() { let g = r.range(0.75, 1.0); let f = NOTE(*m); s = s.mix(bell(f, 0.05 + 0.014 * i as f32, 0.9), 0.62 * g, 0.014 + 0.036 * i as f32).mix(bell(f * 1.008, 0.05, 0.6), 0.22, 0.022 + 0.036 * i as f32) }
    s.drive(1.2).finish(0.3)
}
/// the sting for an elimination: low hit and A at once, D answers and rings. Two notes, dominant to home.
/// a horn note: three saws slightly apart, bright at first
fn brass(f: f32, l: f32) -> S { let mut s = S::zero(l); for d in [0.996, 1.0, 1.005] { s.add(&osc(l, W::Saw, d * 7.3, move |_| f * d), 0.33, 0.0) } s.vlp(0.8, move |t| f * (1.5 + 4.0 * (-(t - 0.02).max(0.0) / 0.10).exp())).hold(0.004, l * 0.35, l * 0.18) }
fn elim(r: &mut Rng, var: usize) -> S {
    S::zero(1.2).mix(thud(73.4, 0.10, 0.4), 1.0, 0.0).mix(S::noise(0.15, r).lp(2400.0).dec(0.0004, 0.028), 0.5, 0.0)
        .mix(brass(NOTE(A4), 0.24), 0.5, 0.0).mix(bell(NOTE(A5), 0.07, 0.9), 0.8, 0.0)
        .mix(brass(NOTE(D5), 0.8), 0.6, 0.125).mix(brass(NOTE(D4), 0.8), 0.35, 0.125).mix(bell(NOTE(D6), 0.20, 0.9), 0.9, 0.125).mix(bell(NOTE(D6) * 1.004, 0.24, 0.3), 0.35, 0.125)
        // four ways to ring out, so a streak never stamps the same sound twice: third inside, sparkle above, weight below, both notes answered
        .mix(match var % 4 { 0 => bell(NOTE(FS6), 0.16, 0.7), 1 => bell(NOTE(A6), 0.14, 0.8), 2 => brass(NOTE(D4 - 12.0), 0.8), _ => bell(NOTE(D7), 0.12, 0.7).mix(bell(NOTE(A6), 0.12, 0.6), 0.6, 0.06) }, [0.40, 0.34, 0.45, 0.30][var % 4], [0.20, 0.25, 0.125, 0.22][var % 4]).finish(0.4)
}
fn hurt_flesh(r: &mut Rng, _: usize) -> S { S::zero(0.32).mix(thud(r.range(88.0, 104.0), 0.050, 0.25), 1.0, 0.0).mix(S::noise(0.15, r).bp(560.0, 0.6).dec(0.0008, 0.026), 0.9, 0.0).mix(cloth(r, 0.12, 2500.0), 0.3, 0.01).mix(click(r, 1500.0, 1.5), 0.3, 0.0).drive(1.6).finish(0.1) }
fn hurt_shield(r: &mut Rng, _: usize) -> S { let f = r.range(660.0, 740.0); S::zero(0.36).mix(zing(r, f, 0.6, 0.055, 0.35), 1.0, 0.0).mix(thud(120.0, 0.034, 0.2), 0.8, 0.0).mix(S::noise(0.08, r).bp(3000.0, 0.5).dec(0.0004, 0.012), 0.5, 0.0).finish(0.12) }
fn self_down(r: &mut Rng) -> S {
    let fall = osc(1.4, W::Tri, 0.0, |t| 110.0 + 150.0 * (-t / 0.22).exp()).lp(900.0).hold(0.01, 0.15, 0.32);
    S::zero(1.45).mix(thud(52.0, 0.20, 0.8), 1.0, 0.0).mix(S::noise(0.5, r).lp(1100.0).dec(0.001, 0.08), 0.7, 0.0).mix(fall, 0.55, 0.03).mix(blip(293.7, 0.3, 0.2), 0.22, 0.05).finish(0.5)
}
fn other_down(r: &mut Rng) -> S { S::zero(0.8).mix(thud(95.0, 0.055, 0.3), 0.9, 0.0).mix(cloth(r, 0.2, 2200.0), 0.5, 0.02).mix(osc(0.6, W::Tri, 0.0, |t| 330.0 + 440.0 * (-t / 0.09).exp()).lp(2400.0).dec(0.004, 0.13), 0.6, 0.0).mix(S::noise(0.5, r).hp(2500.0).swell(0.12, 0.06, 0.15), 0.2, 0.0).finish(0.3) }

// ---------------------------------------------------------------- movement
/// heel strike then toe roll, ~55 ms apart, with a click component that localises well
fn step_grass(r: &mut Rng) -> S { let at = r.range(0.045, 0.065); S::zero(0.24).mix(thud(r.range(82.0, 96.0), 0.022, 0.1), 0.7, 0.0).mix(S::noise(0.12, r).bp(1500.0, 0.6).swell(0.018, 0.010, 0.022), 0.75, 0.0).mix(bits(r, 0.15, 26, 3200.0, 7600.0, 4.0), 0.62, 0.006).mix(S::noise(0.1, r).bp(4200.0, 0.7).dec(0.008, 0.022), 0.55, at).finish(0.08) }
fn step_dirt(r: &mut Rng) -> S { let f = r.range(196.0, 236.0); let at = r.range(0.045, 0.065); S::zero(0.24).mix(thud(r.range(104.0, 122.0), 0.022, 0.1), 1.0, 0.0).mix(S::noise(0.08, r).bp(f * 2.0, 0.9).dec(0.0008, 0.013), 0.95, 0.0).mix(S::noise(0.06, r).bp(1000.0, 0.7).dec(0.0006, 0.007), 0.32, 0.0).mix(bits(r, 0.13, 13, 900.0, 2300.0, 2.4), 0.36, 0.004).mix(S::noise(0.1, r).bp(850.0, 0.7).dec(0.006, 0.018), 0.30, at).finish(0.08) }
fn step_grit(r: &mut Rng, grit: f32, f: f32) -> S { let at = r.range(0.045, 0.065); S::zero(0.24).mix(thud(r.range(92.0, 110.0), 0.022, 0.1), 0.9, 0.0).mix(S::noise(0.1, r).bp(f * 0.5, 0.7).dec(0.001, 0.016), 0.7, 0.0).mix(bits(r, 0.14, 26, f * 0.7, f * 2.0, 2.4), 0.3 + 0.4 * grit, 0.004).mix(S::noise(0.12, r).bp(f, 0.7).dec(0.008, 0.022), 0.45 * grit + 0.12, at).finish(0.08) }
fn step_stone(r: &mut Rng) -> S { let at = r.range(0.05, 0.065); S::zero(0.22).mix(click(r, 1500.0, 1.6), 0.9, 0.0).mix(body(0.08, r, 940.0, &[(1.0, 1.0, 0.007), (2.1, 0.7, 0.005), (3.9, 0.5, 0.003)], 0.1), 0.7, 0.0).mix(thud(128.0, 0.017, 0.1), 0.8, 0.0).mix(S::noise(0.06, r).bp(2500.0, 0.6).dec(0.002, 0.009), 0.45, at).finish(0.07) }
fn step_snow(r: &mut Rng) -> S { let cr = grains(0.14, r, 34, 0.9, |r, _| { let f = r.range(1000.0, 2900.0); S::noise(0.012, r).bp(f, 2.5).dec(0.0004, 0.0030) }); S::zero(0.26).mix(cr, 1.0, 0.005).mix(S::noise(0.16, r).bp(620.0, 0.7).swell(0.05, 0.03, 0.05), 0.9, 0.0).mix(thud(86.0, 0.024, 0.12), 0.7, 0.0).finish(0.08) }
fn step_wood(r: &mut Rng) -> S { let f = r.range(150.0, 185.0); let at = r.range(0.05, 0.07); S::zero(0.28).mix(wood(r, f, 0.2, 0.9), 1.0, 0.0).mix(thud(96.0, 0.026, 0.12), 0.6, 0.0).mix(S::noise(0.03, r).bp(1700.0, 0.7).dec(0.0004, 0.005), 0.5, 0.0).mix(wood(r, f * 1.7, 0.1, 0.5), 0.35, at).finish(0.09) }
fn step_metal(r: &mut Rng) -> S { let f = r.range(290.0, 350.0); let at = r.range(0.05, 0.07); S::zero(0.4).mix(body(0.38, r, f, &PLATE, 0.06).map(|t, x| x * (-t / 0.10).exp()), 1.0, 0.0).mix(thud(110.0, 0.022, 0.12), 0.7, 0.0).mix(click(r, 1800.0, 1.2), 0.5, 0.0).mix(body(0.12, r, f * 1.9, &PLATE, 0.06).map(|t, x| x * (-t / 0.03).exp()), 0.3, at).finish(0.14) }
fn jump(r: &mut Rng, _: usize) -> S { S::zero(0.22).mix(cloth(r, 0.17, 2600.0), 1.0, 0.0).mix(thud(115.0, 0.018, 0.1), 0.5, 0.0).mix(S::noise(0.08, r).bp(1500.0, 0.6).dec(0.002, 0.014), 0.45, 0.0).finish(0.07) }
fn land(r: &mut Rng, hard: f32) -> S {
    let f = 92.0 - 28.0 * hard;
    S::zero(0.3 + 0.25 * hard).mix(thud(f, 0.032 + 0.04 * hard, 0.3), 1.0, 0.0).mix(S::noise(0.2, r).lp(1400.0 + 800.0 * hard).hp(120.0).dec(0.0008, 0.024 + 0.02 * hard), 0.85, 0.0).mix(cloth(r, 0.15, 2600.0), 0.35, 0.02).mix(bits(r, 0.2, 14, 1500.0, 4500.0, 3.5), 0.2 + 0.1 * hard, 0.02).drive(1.0 + 0.7 * hard).finish(0.12)
}
// ---------------------------------------------------------------- loot
const NOTE: fn(f32) -> f32 = |m| midi(m);
/// latch, then the bell climbs the D chord: one more note for each rarity
fn pickup(r: &mut Rng, tier: usize) -> S {
    let seq: &[f32] = [&[D5][..], &[D5, A5], &[D5, FS5, A5], &[D5, FS5, A5, D6], &[D5, FS5, A5, D6, FS6, A6]][tier.min(4)];
    let mut s = S::zero(0.3).mix(clack(r, 1.5, 0.7), 0.6, 0.0).mix(cloth(r, 0.1, 4000.0), 0.3, 0.0);
    for (i, &m) in seq.iter().enumerate() {
        let f = NOTE(m); let t = 0.050 + 0.025 * tier as f32 + if i + 1 == seq.len() { 0.05 } else { 0.0 };
        s = s.mix(bell(f, t, 0.7 + 0.1 * tier as f32), 0.8, 0.012 + i as f32 * 0.050); if tier >= 3 { s = s.mix(bell(f * 1.004, t * 1.2, 0.4), 0.35, 0.012 + i as f32 * 0.050) }
    }
    if tier == 4 { s = s.mix(S::noise(0.7, r).bp(7000.0, 1.0).swell(0.3, 0.12, 0.2), 0.14, 0.0) }
    s.finish(0.15)
}
fn pick_ammo(r: &mut Rng) -> S { let mut s = S::zero(0.22); for i in 0..4 { let k = r.range(1.7, 2.5); s = s.mix(clack(r, k, 0.9), 0.9 - 0.15 * i as f32, i as f32 * r.range(0.018, 0.03)) } s.finish(0.06) }
fn pick_res(r: &mut Rng) -> S { let f = r.range(330.0, 400.0); S::zero(0.2).mix(wood(r, f, 0.12, 0.6), 1.0, 0.0).mix(wood(r, f * 1.3, 0.1, 0.5), 0.7, 0.038).mix(cloth(r, 0.1, 3600.0), 0.4, 0.0).finish(0.06) }
fn dropped(r: &mut Rng) -> S { S::zero(0.3).mix(thud(120.0, 0.022, 0.12), 0.9, 0.0).mix(clack(r, 0.8, 0.9), 0.7, 0.002).mix(clack(r, 1.1, 0.7), 0.35, 0.075).finish(0.08) }
fn locker_open(r: &mut Rng) -> S {
    // latches at once, seal hiss, lid moving from 120 ms and landing; the reveal chord is its own sound
    let hiss = S::noise(0.5, r).hp(2500.0).vlp(0.7, |t| 3500.0 + 7000.0 * (-t / 0.12).exp()).hold(0.004, 0.03, 0.10);
    let hinge = body(0.5, r, 260.0, &PLATE, 0.05).map(|t, x| x * smooth(0.0, 0.03, t) * (-t / 0.12).exp());
    S::zero(0.95).mix(clack(r, 0.8, 1.6), 1.0, 0.0).mix(clack(r, 0.95, 1.6), 0.8, 0.055).mix(hiss, 0.42, 0.08).mix(hinge, 0.55, 0.12).mix(thud(88.0, 0.05, 0.3), 0.8, 0.30).mix(clack(r, 0.5, 1.8), 0.5, 0.30).finish(0.3)
}
/// what is inside: the bell chord opens wider and longer with the best rarity
fn reveal(r: &mut Rng, tier: usize) -> S {
    let seq: &[f32] = [&[D4, D5][..], &[D4, A4, D5], &[D4, A4, D5, FS5], &[D4, A4, D5, FS5, A5], &[D4, A4, D5, FS5, A5, D6, FS6]][tier.min(4)]; let k = tier.min(4) as f32; let mut s = S::zero(0.8 + 0.15 * k);
    for (i, m) in seq.iter().enumerate() { let f = NOTE(*m); let t = 0.11 + 0.028 * k; let on = |t: f32, x: f32| x * smooth(0.0, 0.006, t); s = s.mix(bell(f, t, 0.8).map(on), 0.55, 0.036 * i as f32).mix(bell(f * 1.004, t * 1.15, 0.4).map(on), 0.3, 0.036 * i as f32) }
    if tier >= 3 { s = s.mix(S::noise(0.9, r).bp(6500.0, 1.0).swell(0.35, 0.16, 0.25), 0.05 + 0.03 * k, 0.05) }
    s.finish(0.35)
}
fn supply_call(r: &mut Rng) -> S {
    // distant radio-beacon figure over a cargo-hatch rumble
    let mut s = S::zero(1.45).mix(S::noise(1.2, r).lp4(260.0).swell(0.3, 0.15, 0.35), 0.6, 0.0);
    for (i, (m, l)) in [(74.0, 0.16), (69.0, 0.16), (81.0, 0.55)].iter().enumerate() { let f = NOTE(*m); s = s.mix(osc(*l, W::Tri, 0.0, move |t| f * (1.0 + 0.004 * (TAU * 6.0 * t).sin())).hold(0.01, l * 0.5, l * 0.16), 0.7, 0.1 + i as f32 * 0.17) }
    s.finish(0.35)
}
fn supply_thud(r: &mut Rng) -> S { S::zero(1.0).mix(thud(54.0, 0.13, 0.6), 1.0, 0.0).mix(wood(r, 120.0, 0.4, 1.6), 0.8, 0.0).mix(S::noise(0.3, r).lp(1500.0).dec(0.001, 0.05), 0.8, 0.0).mix(body(0.6, r, 230.0, &PLATE, 0.05), 0.35, 0.006).mix(wood(r, 160.0, 0.3, 1.0), 0.45, 0.13).mix(bits(r, 0.5, 26, 900.0, 3800.0, 5.0), 0.25, 0.05).drive(1.5).finish(0.35) }
fn beep() -> S { let n = |f: f32| modal(0.4, &[(f, 1.0, 0.07), (f * 2.0, 0.3, 0.04), (f * 1.004, 0.6, 0.08)]).map(|t, x| x * smooth(0.0, 0.004, t)); S::zero(0.5).mix(n(NOTE(81.0)), 1.0, 0.0).mix(n(NOTE(76.0)), 0.75, 0.11).finish(0.15) }

// ---------------------------------------------------------------- big things
fn explosion(r: &mut Rng) -> S {
    let l = 1.48; let j = r.range(0.94, 1.06);
    let sub = sine(l, move |t| 38.0 * j * (1.0 + 2.8 * (-t / 0.045).exp())).hold(0.0008, 0.03, 0.12).drive(2.2);
    let blast = S::noise(l, r).vlp(0.8, |t| 260.0 + 5200.0 * (-t / 0.055).exp()).hold(0.0003, 0.015, 0.16).drive(3.5);
    let roar = S::pink(l, r).vlp(0.7, |t| 180.0 + 1500.0 * (-t / 0.25).exp()).hold(0.03, 0.10, 0.30).drive(2.0);
    let crack = S::noise(0.2, r).hp(1200.0).dec(0.0001, 0.018).drive(3.0);
    S::zero(l).mix(sub, 0.85, 0.0).mix(blast, 1.15, 0.0).mix(roar, 0.95, 0.02).mix(crack, 0.65, 0.0).mix(S::noise(0.5, r).lp4(700.0).dec(0.004, 0.08), 0.5, 0.085).drive(1.8)
        .mix(chips(r, 0.9, 22, 900.0, 4200.0), 0.10, 0.3).taps(&[(0.013, 0.14), (0.031, 0.11), (0.057, 0.08)], 1200.0).cut(l).finish(0.6)
}
fn explosion_far(r: &mut Rng) -> S {
    let l = 1.48; let mut s = S::zero(l).mix(sine(l, |t| 46.0 * (1.0 + 0.9 * (-t / 0.05).exp())).hold(0.006, 0.03, 0.10).drive(1.6), 0.8, 0.0).mix(S::noise(l, r).vlp(0.7, |t| 150.0 + 800.0 * (-t / 0.12).exp()).hold(0.004, 0.02, 0.2), 0.9, 0.0);
    for i in 0..5 { let at = 0.09 + 0.13 * i as f32 * r.range(0.8, 1.2); s = s.mix(S::noise(0.5, r).lp4(420.0 - 45.0 * i as f32).dec(0.02, 0.10), 0.42 * 0.74f32.powi(i), at) }
    s.cut(l).hp(48.0).pk(240.0, 0.6, 5.0).finish(0.6)
}
fn debris(r: &mut Rng) -> S { S::zero(1.4).mix(grains(1.2, r, 34, 0.9, |r, _| { let f = r.range(500.0, 2600.0); let k = r.range(0.5, 1.2); if r.chance(0.5) { wood(r, f * 0.6, 0.08, 0.5 * k) } else { body(0.06, r, f, &[(1.0, 1.0, 0.008), (1.7, 0.8, 0.006), (2.8, 0.5, 0.004)], 0.1) } }), 1.0, 0.0).mix(bits(r, 1.2, 40, 2000.0, 6000.0, 3.0), 0.3, 0.0).finish(0.4) }
fn nade_bounce(r: &mut Rng) -> S { let f = r.range(980.0, 1240.0); S::zero(0.26).mix(body(0.2, r, f, &[(1.0, 1.0, 0.030), (1.57, 0.8, 0.022), (2.71, 0.5, 0.012)], 0.03), 1.0, 0.0).mix(thud(180.0, 0.016, 0.1), 0.8, 0.0).mix(click(r, 2000.0, 1.0), 0.5, 0.0).finish(0.08) }
/// The dry snap of cloth and lines that go tight; the canopy fills in `glider_open`
fn glider_snap(r: &mut Rng) -> S {
    let mut s = S::zero(0.32).mix(S::noise(0.12, r).hp(900.0).lp(7000.0).dec(0.0003, 0.012).drive(2.0), 1.0, 0.0).mix(S::noise(0.2, r).bp(640.0, 0.8).dec(0.001, 0.028).drive(1.6), 0.8, 0.002);
    for i in 0..4 { let k = 1.0 + 0.16 * i as f32; s = s.mix(clack(r, k, 0.9), 0.34, 0.004 + 0.013 * i as f32) } s.mix(thud(118.0, 0.03, 0.2), 0.7, 0.0).finish(0.06)
}
fn glider_open(r: &mut Rng) -> S {
    // starts 0.05 s after the snap: the cloth fills with a deep whump to 0.23 s, then the bar creaks under the weight and settles
    let whump = S::noise(0.6, r).vlp(0.8, |t| 330.0 + 1500.0 * smooth(0.0, 0.07, t) * (-t / 0.09).exp()).hold(0.075, 0.06, 0.09).drive(2.0); let belly = sine(0.6, |t| 58.0 + 34.0 * (-t / 0.08).exp()).hold(0.06, 0.05, 0.10).drive(3.0);
    let f = r.range(330.0, 390.0); let creak = grains(0.34, r, 26, 0.7, move |r, u| { let g = f * (1.0 + 0.35 * u) * r.range(0.97, 1.03); body(0.05, r, g, &[(1.0, 1.0, 0.010), (2.3, 0.5, 0.006), (3.7, 0.25, 0.004)], 0.08) });
    S::zero(0.95).mix(whump, 1.0, 0.0).mix(belly, 1.1, 0.01).mix(S::noise(0.5, r).bp(300.0, 0.8).hold(0.07, 0.07, 0.07).norm(), 0.75, 0.0).mix(cloth(r, 0.34, 3000.0), 0.45, 0.02).mix(creak, 0.30, 0.23).mix(clack(r, 0.6, 1.1), 0.28, 0.21).finish(0.3)
}
fn glider_close(r: &mut Rng) -> S { let mut s = S::zero(0.5).mix(cloth(r, 0.28, 3000.0), 1.0, 0.0); for i in 0..4 { let k = 1.3 - 0.13 * i as f32; s = s.mix(clack(r, k, 0.8), 0.5, 0.06 + 0.032 * i as f32) } s.mix(thud(130.0, 0.03, 0.15), 0.6, 0.2).finish(0.15) }
fn horn(r: &mut Rng) -> S {
    let v = |f: f32, l: f32| { let mut s = S::zero(l); for d in [0.995, 1.0, 1.006] { s.add(&osc(l, W::Saw, d * 3.1, move |t| f * d * (1.0 - 0.03 * (-t / 0.04).exp())), 0.33, 0.0) } s.lp4(1100.0).hold(0.05, l - 0.3, 0.08) };
    let mut s = S::zero(1.45); for f in [146.8, 220.0, 293.7] { s = s.mix(v(f, 1.2), 0.45, 0.0) } s.mix(S::noise(1.2, r).bp(900.0, 0.6).hold(0.05, 0.9, 0.08), 0.06, 0.0).finish(0.3)
}
fn hatch(r: &mut Rng) -> S { let w = S::noise(1.0, r).vbp(0.6, |t| 350.0 + 1900.0 * smooth(0.0, 0.35, t)).swell(0.28, 0.13, 0.30); S::zero(1.1).mix(clack(r, 0.5, 1.8), 0.8, 0.0).mix(thud(82.0, 0.05, 0.3), 0.7, 0.0).mix(w, 1.0, 0.03).finish(0.4) }
fn storm_warn(r: &mut Rng) -> S {
    // weather-station klaxon: two slow swells a fourth apart
    let t = |f: f32| { let l = 0.62; let mut s = S::zero(l); for d in [0.997, 1.003] { s.add(&osc(l, W::Saw, d * 2.7, move |x| f * d * (0.94 + 0.06 * smooth(0.0, 0.12, x))), 0.5, 0.0) } s.lp4(1500.0).hold(0.06, 0.28, 0.09) };
    S::zero(1.48).mix(t(220.0), 0.8, 0.0).mix(t(293.7), 1.0, 0.56).mix(t(146.8), 0.45, 0.56).mix(S::noise(1.3, r).bp(500.0, 0.5).swell(0.7, 0.4, 0.4), 0.18, 0.0).finish(0.35)
}
fn storm_move(r: &mut Rng) -> S {
    let mut s = S::zero(1.48).mix(thunder(r).cut(1.4), 1.0, 0.0);
    for (f, g) in [(73.4, 0.8), (110.0, 0.5), (155.6, 0.3)] { s = s.mix(osc(1.4, W::Saw, f * 0.37, move |t| f * (1.0 + 0.02 * smooth(0.0, 1.0, t))).lp4(620.0).hold(0.22, 0.45, 0.2), g * 0.7, 0.0) } s.finish(0.5)
}
fn storm_zap(r: &mut Rng) -> S { let z = grains(0.28, r, 26, 1.4, |r, _| { let f = r.range(1500.0, 6000.0); S::noise(0.02, r).bp(f, 1.2).dec(0.0001, 0.0025) }); S::zero(0.4).mix(z, 1.0, 0.0).mix(osc(0.3, W::Saw, 0.0, |t| 110.0 + 30.0 * (TAU * 27.0 * t).sin()).bp(900.0, 0.6).dec(0.002, 0.07), 0.6, 0.0).mix(thud(95.0, 0.03, 0.2), 0.5, 0.0).finish(0.12) }
fn thunder(r: &mut Rng) -> S {
    let l = 1.48; let mut s = S::zero(l).mix(S::noise(0.3, r).hp(300.0).lp(3500.0).dec(0.002, 0.03), 0.35, 0.02);
    for i in 0..9 { let at = r.f().powf(1.3) * 0.85; let f = r.range(120.0, 520.0); s = s.mix(S::noise(0.6, r).lp4(f).dec(0.012, r.range(0.06, 0.16)), r.range(0.4, 1.0) * (1.0 - 0.05 * i as f32), at) }
    s.mix(S::noise(l, r).lp4(130.0).hold(0.05, 0.3, 0.3), 0.8, 0.0).drive(1.4).finish(0.6)
}
fn heal_done(r: &mut Rng) -> S { let mut s = S::zero(0.8).mix(cloth(r, 0.12, 3000.0), 0.4, 0.0); for (i, m) in [FS5 - 12.0, A4, D5].iter().enumerate() { s = s.mix(bell(NOTE(*m), 0.11, 0.6).map(|t, x| x * smooth(0.0, 0.006, t)), 0.7, 0.03 + 0.06 * i as f32) } s.finish(0.25) }
fn shield_done(r: &mut Rng) -> S { let up = sine(0.45, |t| 440.0 + 734.7 * smooth(0.0, 0.24, t)).swell(0.2, 0.11, 0.07); S::zero(0.85).mix(up, 0.5, 0.0).mix(bell(NOTE(D6), 0.11, 0.9), 0.9, 0.22).mix(bell(NOTE(A6) * 1.004, 0.09, 0.5), 0.5, 0.22).mix(bell(NOTE(D5), 0.12, 0.6), 0.6, 0.22).mix(clack(r, 1.6, 0.8), 0.4, 0.215).finish(0.25) }
fn ui_click(r: &mut Rng) -> S { S::zero(0.14).mix(wood(r, 587.3, 0.1, 0.5), 0.8, 0.0).mix(blip(1174.7, 0.018, 0.3), 0.5, 0.0).mix(click(r, 2500.0, 0.8), 0.35, 0.0).finish(0.05) }
fn ui_hover(r: &mut Rng) -> S { S::zero(0.08).mix(blip(NOTE(A6), 0.008, 0.2), 1.0, 0.0).mix(click(r, 3500.0, 0.5), 0.25, 0.0).finish(0.03) }
/// two wooden pegs seating in turn
fn pegs(r: &mut Rng, a: f32, b: f32, gap: f32, tau: f32) -> S { S::zero(gap + tau * 7.0 + 0.05).mix(wood(r, NOTE(a), 0.1, 0.5), 0.8, 0.0).mix(blip(NOTE(a + 12.0), 0.014, 0.3), 0.4, 0.0).mix(click(r, 2500.0, 0.8), 0.35, 0.0).mix(wood(r, NOTE(b), 0.1, 0.5), 0.7, gap).mix(blip(NOTE(b + 12.0), tau, 0.3), 0.5, gap) }
/// a knob between two stations: the click of the wheel, a rush, a scrap of somebody else's programme
fn radio_knob(r: &mut Rng) -> S { let f = r.range(700.0, 1300.0); S::zero(0.34).mix(clack(r, 2.4, 0.4), 0.5, 0.0).mix(S::noise(0.26, r).vbp(0.9, move |t| f + 9000.0 * (t - 0.10).abs()).swell(0.08, 0.05, 0.07).norm(), 0.6, 0.01).mix(bits(r, 0.22, 12, 1200.0, 6000.0, 1.2), 0.5, 0.02).mix(osc(0.12, W::Saw, 0.0, move |t| f * 0.5 * (1.0 + 2.0 * t)).bp(f, 3.0).swell(0.05, 0.03, 0.03).norm(), 0.22, 0.07).finish(0.05) }
fn ui_confirm(r: &mut Rng) -> S { pegs(r, D5, A5, 0.075, 0.05).mix(bell(NOTE(D6), 0.12, 0.6), 0.5, 0.075).mix(thud(110.0, 0.03, 0.15), 0.5, 0.0).finish(0.2) }
fn ui_back(r: &mut Rng) -> S { pegs(r, A4, D4, 0.055, 0.018).finish(0.05) }
fn ui_slot(r: &mut Rng) -> S { S::zero(0.09).mix(clack(r, 2.1, 0.5), 0.9, 0.0).mix(blip(NOTE(FS6), 0.007, 0.3), 0.5, 0.004).finish(0.03) }
fn ui_toggle(r: &mut Rng) -> S { S::zero(0.09).mix(wood(r, NOTE(A5), 0.07, 0.4), 0.9, 0.0).mix(click(r, 3000.0, 0.6), 0.4, 0.0).finish(0.03) }
fn ui_marker(r: &mut Rng) -> S { S::zero(0.4).mix(wood(r, NOTE(D5), 0.1, 0.6), 0.9, 0.0).mix(click(r, 2200.0, 1.0), 0.5, 0.0).mix(bell(NOTE(FS6), 0.05, 0.6), 0.55, 0.012).finish(0.1) }
/// the survey map: two folds of heavy paper and the board it lands on
fn map_sheet(r: &mut Rng, open: bool) -> S {
    if open { S::zero(0.42).mix(paper(r, 0.12, 22), 0.8, 0.0).mix(paper(r, 0.17, 34), 1.0, 0.10).mix(wood(r, NOTE(A4), 0.12, 0.6), 0.45, 0.0).mix(wood(r, NOTE(D5), 0.12, 0.6), 0.55, 0.20).finish(0.1) }
    else { S::zero(0.3).mix(paper(r, 0.15, 28), 1.0, 0.0).mix(wood(r, NOTE(D4), 0.12, 0.6), 0.6, 0.13).finish(0.08) }
}

// ---------------------------------------------------------------- wildlife
fn chirp(l: f32, f0: f32, f1: f32, bow: f32) -> S { sine(l, move |t| { let u = t / l; f0 + (f1 - f0) * u + bow * (std::f32::consts::PI * u).sin() }).map(move |t, x| x * (std::f32::consts::PI * (t / l).min(1.0)).sin().max(0.0).powf(0.8)) }
fn bird_a(r: &mut Rng, _: usize) -> S { let mut s = S::zero(0.2); let mut t = 0.0; let b = r.range(2900.0, 3700.0); for _ in 0..3 + r.below(4) { let l = r.range(0.05, 0.10); let (a, c, d) = (b * r.range(0.9, 1.25), b * r.range(0.8, 1.2), r.range(-400.0, 700.0)); s = s.mix(chirp(l, a, c, d), r.range(0.6, 1.0), t); t += l + r.range(0.03, 0.09) } s.finish(0.02) }
fn bird_b(r: &mut Rng, _: usize) -> S { let f = r.range(4300.0, 5200.0); let rate = r.range(24.0, 32.0); let l = r.range(0.45, 0.8); sine(l, move |t| f + 500.0 * (TAU * rate * t).sin()).map(move |t, x| x * (0.5 - 0.5 * (TAU * rate * t).cos()) * (std::f32::consts::PI * t / l).sin().max(0.0)).finish(0.05) }
fn bird_c(r: &mut Rng, _: usize) -> S { let f = r.range(560.0, 680.0); let mut s = S::zero(1.1); for (at, l, k) in [(0.0, 0.16, 1.0), (0.24, 0.36, 1.12), (0.70, 0.22, 0.98)] { s = s.mix(chirp(l, f * k, f * k * 0.96, f * 0.05).mix(chirp(l, f * k * 2.0, f * k * 1.92, 0.0), 0.12, 0.0), 0.9, at) } s.lp(2500.0).finish(0.1) }
/// seven birds leave at once: each beats fast and hard, then slower and further off
/// a pillow's breath and a flutter that thins out
fn feather_puff(r: &mut Rng) -> S { let f = r.range(520.0, 680.0); let mut s = S::zero(0.8).mix(S::noise(0.2, r).bp(f, 0.7).dec(0.004, 0.045), 1.0, 0.0).mix(thud(120.0, 0.03, 0.15), 0.5, 0.0); let mut t = 0.05; for i in 0..6 { s = s.mix(S::noise(0.07, r).bp(1500.0 - 110.0 * i as f32, 0.9).swell(0.016, 0.01, 0.02).norm(), 0.42 * 0.72f32.powi(i), t); t += r.range(0.055, 0.085) } s.finish(0.25) }
/// a skin full of air: one round tone that falls a little, and the slap of the contact
fn ball(r: &mut Rng, f: f32, ring: f32) -> S { let f = f * r.range(0.95, 1.05); S::zero(0.4).mix(sine(0.35, move |t| f * (1.0 + 0.35 * (-t / 0.012).exp())).dec(0.001, ring), 1.0, 0.0).mix(sine(0.2, move |_| f * 2.31).dec(0.001, ring * 0.4), 0.3, 0.0).mix(S::noise(0.05, r).bp(1100.0, 0.7).dec(0.0004, 0.009), 0.6, 0.0).finish(0.1) }
/// hollow plastic on the ground, twice, and the rubber foot after it
fn cone(r: &mut Rng) -> S { let f = r.range(330.0, 390.0); let b = |r: &mut Rng, k: f32| body(0.2, r, f * k, &[(1.0, 1.0, 0.034), (2.13, 0.6, 0.02), (3.4, 0.3, 0.012)], 0.05); S::zero(0.5).mix(b(r, 1.0), 1.0, 0.0).mix(b(r, 1.12), 0.55, 0.095).mix(thud(140.0, 0.022, 0.12), 0.6, 0.0).mix(thud(110.0, 0.02, 0.1), 0.4, 0.1).mix(slide(r, 0.16, 1500.0, 900.0), 0.16, 0.11).finish(0.12) }
fn pail(r: &mut Rng) -> S { let f = r.range(520.0, 610.0); S::zero(0.4).mix(body(0.22, r, f, &[(1.0, 1.0, 0.04), (1.72, 0.6, 0.026), (2.9, 0.35, 0.014)], 0.05), 1.0, 0.0).mix(clack(r, 1.7, 0.6), 0.35, 0.07).mix(thud(170.0, 0.016, 0.1), 0.5, 0.0).finish(0.1) }
/// an empty bottle: a clear ring with a dull neck note under it
fn bottle(r: &mut Rng) -> S { let f = r.range(2050.0, 2450.0); S::zero(0.6).mix(body(0.45, r, f, &[(1.0, 1.0, 0.085), (1.58, 0.55, 0.06), (2.42, 0.4, 0.04), (0.42, 0.35, 0.03)], 0.03), 1.0, 0.0).mix(clack(r, 2.6, 0.5), 0.35, 0.0).finish(0.15) }
fn tin(r: &mut Rng) -> S { let f = r.range(960.0, 1160.0); S::zero(0.4).mix(body(0.24, r, f, &[(1.0, 1.0, 0.03), (1.83, 0.8, 0.024), (2.71, 0.6, 0.018), (4.1, 0.4, 0.01)], 0.08), 1.0, 0.0).mix(clack(r, 2.0, 0.9), 0.45, 0.004).finish(0.1) }
fn sand_fall(r: &mut Rng) -> S { S::zero(0.8).mix(S::noise(0.6, r).bp(1900.0, 0.5).swell(0.03, 0.05, 0.16), 1.0, 0.0).mix(thud(95.0, 0.035, 0.15), 0.6, 0.0).mix(bits(r, 0.55, 26, 1800.0, 5200.0, 3.0), 0.3, 0.02).finish(0.25) }
fn wings(r: &mut Rng) -> S {
    let l = 1.45; let mut s = S::zero(l); for b in 0..7 { let (mut t, mut dt, f) = (0.02 * b as f32 + r.range(0.0, 0.10), r.range(0.085, 0.115), r.range(700.0, 1250.0)); while t < l - 0.14 { let far = t / l; let n = S::noise(0.09, r).bp(f * (1.0 - 0.25 * far), 0.8).swell(0.022, 0.012, 0.022).norm(); s = s.mix(n, (1.0 - far).powf(1.3) * r.range(0.6, 1.0), t); dt *= 1.05; t += dt * r.range(0.94, 1.06) } }
    s.mix(rustle(r, 0.5, 14), 0.35, 0.0).finish(0.4)
}
/// small wings: faster and lighter than a gull's
fn flutter(r: &mut Rng) -> S { let l = 0.7; let mut s = S::zero(l); for b in 0..5 { let (mut t, f) = (0.015 * b as f32 + r.range(0.0, 0.05), r.range(1500.0, 2600.0)); while t < l - 0.06 { let far = t / l; let n = S::noise(0.04, r).bp(f, 0.9).swell(0.01, 0.006, 0.012).norm(); s = s.mix(n, (1.0 - far).powf(1.2) * r.range(0.6, 1.0), t); t += r.range(0.042, 0.055) } } s.finish(0.2) }
/// two or three hoarse calls, each falling a little
fn caw(r: &mut Rng) -> S { let f = r.range(410.0, 500.0); let mut s = S::zero(1.1); let mut t = 0.0; for i in 0..2 + r.below(2) { let l = r.range(0.2, 0.28); let k = f * (1.0 - 0.03 * i as f32); let rough = S::noise(l, r).bp(1500.0, 0.9).norm();
    let v = osc(l, W::Saw, 0.0, move |x| k * (0.92 + 0.16 * smooth(0.0, 0.04, x) - 0.24 * x / l)).map(move |x, v| v * (0.72 + 0.28 * (x * TAU * 74.0).sin())).mix(rough, 0.45, 0.0).bp(1250.0, 0.9).map(move |x, v| v * smooth(0.0, 0.02, x) * smooth(l, l - 0.07, x)).norm(); s = s.mix(v, 0.9, t); t += l + r.range(0.07, 0.13) } s.finish(0.08) }
/// a scatter of short clear notes that jump up and down
fn chirps(r: &mut Rng) -> S { let mut s = S::zero(0.8); let mut t = 0.0; for _ in 0..4 + r.below(4) { let l = r.range(0.035, 0.075); let (a, b) = (r.range(3300.0, 4300.0), r.range(3800.0, 5200.0)); s = s.mix(osc(l, W::Sin, 0.0, move |x| a + (b - a) * (std::f32::consts::PI * x / l).sin()).map(move |x, v| v * (std::f32::consts::PI * x / l).sin().max(0.0)), r.range(0.5, 0.9), t); t += l + r.range(0.03, 0.08) } s.finish(0.05) }
fn gull(r: &mut Rng, _: usize) -> S { let f = r.range(1050.0, 1250.0); let mut s = S::zero(0.4); let mut t = 0.0; for i in 0..2 + r.below(3) { let l = r.range(0.18, 0.3); let k = f * (1.0 - 0.05 * i as f32); s = s.mix(osc(l, W::Saw, 0.0, move |x| k * (0.75 + 0.45 * smooth(0.0, 0.05, x) - 0.35 * x / l)).bp(2300.0, 1.2).map(move |x, v| v * (std::f32::consts::PI * x / l).sin().max(0.0)), 0.9, t); t += l + 0.05 } s.finish(0.05) }

// ---------------------------------------------------------------- loops (seamless; modulators complete whole cycles)
const X: f32 = 0.7;
fn cyc(k: f32, l: f32) -> f32 { TAU * k / l }
fn loop_wind(r: &mut Rng) -> S {
    let l = 9.0; let a = looped(S::pink(l + X, r).hp(70.0).lp(520.0), X).norm(); let b = looped(S::noise(l + X, r).bp(1100.0, 0.8), X).norm();
    a.mix(b.map(|t, x| x * (0.55 + 0.27 * (t * cyc(2.0, l) + 1.0).sin() + 0.18 * (t * cyc(5.0, l)).sin())), 0.5, 0.0).map(|t, x| x * (0.75 + 0.18 * (t * cyc(1.0, l)).sin() + 0.12 * (t * cyc(3.0, l) + 2.0).sin()))
}
fn loop_rush(r: &mut Rng) -> S {
    let l = 6.0; let a = looped(S::noise(l + X, r).hp(180.0).lp(1900.0), X).norm(); let b = looped(S::noise(l + X, r).hp(2200.0).lp(7500.0), X).norm(); let c = looped(S::noise(l + X, r).lp4(160.0), X).norm();
    a.mix(b, 0.30, 0.0).mix(c.map(|t, x| x * (0.7 + 0.3 * (t * cyc(31.0, l)).sin())), 0.7, 0.0).map(|t, x| x * (0.85 + 0.10 * (t * cyc(4.0, l)).sin() + 0.06 * (t * cyc(11.0, l)).sin()))
}
/// wind in the lines of the glider: a few thin whistles that waver against each other
fn loop_lines(r: &mut Rng) -> S {
    let l = 6.0; let mut o = S::zero(l); for (k, (f, g, w)) in [(980.0f32, 1.0f32, 3.0f32), (1330.0, 0.7, 5.0), (1870.0, 0.4, 7.0)].into_iter().enumerate() { let p = k as f32 * 2.1; let n = looped(S::noise(l + X, r).bp(f, 16.0), X).norm(); o = o.mix(n.map(move |t, x| x * (0.6 + 0.4 * (t * cyc(w, l) + p).sin())), g, 0.0) }
    o.mix(looped(S::noise(l + X, r).bp(3100.0, 1.2), X).norm(), 0.10, 0.0)
}
fn loop_flutter(r: &mut Rng) -> S {
    // fabric flapping: ~13 Hz luffing with uneven strength, over hiss of the wing
    let l = 4.0; let n = looped(S::noise(l + X, r).hp(110.0).lp(1500.0), X).norm(); let h = looped(S::noise(l + X, r).bp(2600.0, 0.6), X).norm();
    let amp: Vec<f32> = (0..52).map(|_| r.range(0.35, 1.0)).collect();
    n.map(|t, x| { let p = t * 52.0 / l; let i = p as usize % 52; let u = p.fract(); let a = amp[i]; x * (0.16 + a * (1.0 - (-u * 30.0).exp()) * (-u * 4.5).exp() * 1.6) }).mix(h, 0.16, 0.0)
}
fn loop_rotor(r: &mut Rng) -> S {
    // two rotors slightly out of step, gearbox whine and turbine
    let l = 4.0; let n = looped(S::noise(l + X, r).hp(60.0).lp(900.0), X).norm(); let j = looped(S::noise(l + X, r).bp(3000.0, 0.5), X).norm();
    let blade = |t: f32, k: f32, ph: f32| { let u = (t * k / l + ph).fract(); (-u * 7.0).exp() * smooth(0.0, 0.06, u) };
    let chop = n.map(|t, x| x * (0.18 + 0.9 * blade(t, 48.0, 0.0) + 0.75 * blade(t, 50.0, 0.4)));
    let thump = S::zero(l).map(|t, _| { let f = |k: f32, ph: f32| blade(t, k, ph) * (((t * k / l + ph).fract()) * l / k * TAU * 62.0).sin(); f(48.0, 0.0) + 0.85 * f(50.0, 0.4) });
    let whine = S::zero(l).map(|t, _| { let w = |k: f32| (t * cyc(k, l)).sin(); (0.5 * w(860.0) + 0.35 * w(1724.0) + 0.2 * w(2592.0) + 0.16 * w(5200.0)) * (0.8 + 0.2 * w(3.0)) + 0.5 * w(388.0) + 0.35 * w(776.0) });
    S::zero(l).mix(chop, 0.95, 0.0).mix(thump, 0.9, 0.0).mix(whine, 0.13, 0.0).mix(j, 0.16, 0.0)
}
fn loop_squall(r: &mut Rng) -> S {
    let l = 9.0; let a = looped(S::noise(l + X, r).lp4(230.0).hp(35.0), X).norm(); let b = looped(S::pink(l + X, r).hp(250.0).lp(1700.0), X).norm(); let c = looped(S::noise(l + X, r).bp(620.0, 5.0), X).norm();
    a.map(|t, x| x * (0.8 + 0.2 * (t * cyc(7.0, l)).sin())).mix(b.map(|t, x| x * (0.7 + 0.2 * (t * cyc(2.0, l)).sin() + 0.12 * (t * cyc(5.0, l)).sin())), 0.75, 0.0).mix(c.map(|t, x| x * (0.4 + 0.4 * (t * cyc(3.0, l) + 1.0).sin()).max(0.0)), 0.32, 0.0)
}
fn loop_static(r: &mut Rng) -> S {
    let l = 5.0; let mut o = vec![0.0f32; ns(l)]; let n = o.len();
    for _ in 0..190 { let at = r.below(n); let f = r.range(1400.0, 7000.0); let g = r.f().powi(2) + 0.1; let s = S::noise(0.016, r).bp(f, 1.5).dec(0.0001, 0.002).norm(); for (i, x) in s.0.iter().enumerate() { o[(at + i) % n] += x * g } }
    let hum = S::zero(l).map(|t, _| { let w = |k: f32| (t * cyc(k, l)).sin(); (w(500.0) + 0.6 * w(1000.0) + 0.5 * w(1500.0) + 0.3 * w(3010.0)) * (0.55 + 0.3 * w(3.0) + 0.15 * w(17.0)) });
    S(o).mix(hum, 0.07, 0.0)
}
fn loop_sea(r: &mut Rng) -> S {
    let l = 13.0; let a = looped(S::pink(l + X, r).hp(90.0).lp(900.0), X).norm(); let b = looped(S::noise(l + X, r).hp(900.0).lp(5500.0), X).norm();
    // two overlapping wave sets: slow build, quick break, long fizz
    let wave = move |t: f32, k: f32, ph: f32| { let u = (t * k / l + ph).fract(); if u < 0.42 { smooth(0.0, 0.42, u).powi(2) } else { (-(u - 0.42) * 6.0).exp() * smooth(1.0, 0.85, u) } };
    a.map(|t, x| x * (0.38 + 0.6 * wave(t, 2.0, 0.0) + 0.45 * wave(t, 3.0, 0.3))).mix(b.map(|t, x| x * (0.05 + 0.6 * wave(t, 2.0, 0.96) + 0.4 * wave(t, 3.0, 0.27))), 0.62, 0.0)
}
fn loop_leaves(r: &mut Rng) -> S { let l = 8.0; let a = looped(S::noise(l + X, r).hp(1300.0).lp(6500.0), X).norm(); let b = looped(S::pink(l + X, r).hp(200.0).lp(900.0), X).norm(); a.map(|t, x| x * (0.4 + 0.3 * (t * cyc(1.0, l)).sin() + 0.18 * (t * cyc(4.0, l) + 1.3).sin())).mix(b, 0.5, 0.0) }
fn loop_insects(r: &mut Rng) -> S {
    let l = 6.0; let mut o = S::zero(l);
    for i in 0..5 {
        let k = (r.range(4100.0, 5600.0) * l).round(); let rep = 6.0 + (i as f32) * 2.0; let trill = (r.range(38.0, 60.0) * l / rep).round() * rep; let ph = r.f(); let g = r.range(0.4, 1.0); let duty = r.range(0.3, 0.6);
        o = o.mix(S::zero(l).map(|t, _| { let u = (t * rep / l + ph).fract(); (t * cyc(k, l)).sin() * (0.5 - 0.5 * (t * cyc(trill, l)).cos()) * smooth(0.0, 0.08, u) * smooth(duty, duty - 0.12, u) }), g, 0.0)
    } o
}
fn loop_room(r: &mut Rng) -> S { looped(S::pink(5.0 + X, r).hp(60.0).lp(380.0), X).norm() }
fn loop_heart(_: &mut Rng) -> S { let b = |f: f32| sine(0.3, move |t| f * (1.0 + 0.7 * (-t / 0.02).exp())).dec(0.008, 0.055).drive(2.5); let mut s = S::zero(0.86).mix(b(58.0), 1.0, 0.03).mix(b(68.0), 0.7, 0.27).lp(420.0); s.0.truncate(ns(0.86)); s.map(|t, x| x * smooth(0.86, 0.80, t)) }
fn loop_rocket(r: &mut Rng) -> S { let l = 3.0; let a = looped(S::noise(l + X, r).hp(120.0).lp(1300.0), X).norm(); let b = looped(S::noise(l + X, r).bp(3800.0, 0.6), X).norm(); a.map(|t, x| x * (0.8 + 0.25 * (t * cyc(75.0, l)).sin())).drive(1.8).mix(b, 0.35, 0.0) }
fn wraps(r: &mut Rng, l: f32, ev: Vec<(f32, S, f32)>) -> S { let mut o = vec![0.0; ns(l)]; let n = o.len(); for (at, s, g) in ev { let s = s.norm(); for (i, x) in s.0.iter().enumerate() { o[(ns(at) + i) % n] += x * g } } let _ = r; S(o) }
fn loop_wrap(r: &mut Rng) -> S {
    let mut ev = vec![]; for i in 0..4 { let t = 0.1 + i as f32 * 0.55; let c = cloth(r, 0.30, 4200.0); ev.push((t, c, 0.8)); let rip = S::noise(0.09, r).bp(2600.0, 0.8).map(|t, x| x * (0.5 + 0.5 * (TAU * 95.0 * t).sin())).dec(0.004, 0.03); if i % 2 == 1 { ev.push((t + 0.32, rip, 0.6)) } } wraps(r, 2.2, ev)
}
fn loop_medkit(r: &mut Rng) -> S {
    let mut ev = vec![]; for i in 0..3 { let t = 0.05 + i as f32 * 0.9; ev.push((t, clack(r, 1.6, 0.8), 0.5)); ev.push((t + 0.12, clack(r, 2.1, 0.7), 0.35)); ev.push((t + 0.3, cloth(r, 0.35, 3400.0), 0.7)); ev.push((t + 0.68, S::noise(0.12, r).hp(3000.0).dec(0.02, 0.03), 0.3)) } wraps(r, 2.7, ev)
}
fn recorded(bytes: &[u8]) -> crate::dsp::S {
    crate::dsp::S(bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect())
}
