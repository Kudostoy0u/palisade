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
        impl Sfx { pub const ALL: &'static [Sfx] = &[$(Sfx::$n),*]; pub fn def(self) -> &'static Def { &DEFS[self as usize] } }
        pub static DEFS: &[Def] = &[$(Def { name: stringify!($n), vars: $v, loud: $l, near: $near, far: $far, prio: $p, send: $s, jit: $j, duck: $d, cap: $c, bus: Bus::$b, looped: $lp, gen: $g }),*];
    };
}
sfx! {
// name       vars loud  near far  prio send jit  duck cap bus loop recipe
ShotAr:         5, -13.0, 7.0, 220.0, 200, 0.16, 0.015, 0.7, 8, World, false, |r, _| gun(r, &AR);
ShotPump:       4, -9.5,  8.0, 240.0, 210, 0.22, 0.012, 1.0, 5, World, false, |r, _| gun(r, &PUMP);
ShotTac:        4, -11.0, 8.0, 220.0, 205, 0.20, 0.015, 0.9, 6, World, false, |r, _| gun(r, &TAC);
ShotSmg:        6, -14.5, 6.0, 190.0, 195, 0.14, 0.018, 0.6, 8, World, false, |r, _| gun(r, &SMG);
ShotPistol:     5, -13.0, 6.0, 190.0, 195, 0.16, 0.015, 0.6, 6, World, false, |r, _| gun(r, &PISTOL);
ShotSniper:     4, -9.0,  10.0, 320.0, 215, 0.26, 0.010, 1.0, 4, World, false, |r, _| gun(r, &SNIPER);
ShotLauncher:   4, -10.5, 8.0, 260.0, 215, 0.22, 0.030, 1.0, 4, World, false, |r, _| launcher(r);
TailLight:      4, -26.5, 14.0, 300.0, 90, 0.10, 0.03, 0.2, 5, World, false, |r, _| tail(r, 0.55, 3000.0, 0.07, 0.2);
TailPistol:     4, -25.0, 14.0, 300.0, 90, 0.10, 0.03, 0.2, 4, World, false, |r, _| tail(r, 0.80, 2300.0, 0.10, 0.4);
TailRifle:      4, -22.0, 18.0, 380.0, 95, 0.10, 0.03, 0.3, 5, World, false, |r, _| tail(r, 1.1, 2100.0, 0.17, 0.6);
TailShotgun:    4, -19.5, 18.0, 360.0, 96, 0.10, 0.03, 0.3, 4, World, false, |r, _| tail(r, 1.35, 1200.0, 0.24, 1.2);
TailTac:        4, -21.0, 18.0, 340.0, 95, 0.10, 0.03, 0.3, 4, World, false, |r, _| tail(r, 0.95, 1800.0, 0.14, 0.6);
TailLauncher:   4, -22.0, 18.0, 340.0, 95, 0.10, 0.03, 0.3, 3, World, false, |r, _| tail(r, 1.20, 700.0, 0.22, 1.4);
TailSniper:     4, -18.5, 26.0, 520.0, 100, 0.10, 0.02, 0.4, 3, World, false, |r, _| tail(r, 1.48, 1900.0, 0.27, 1.0);
FarLight:       4, -20.0, 45.0, 420.0, 150, 0.22, 0.03, 0.1, 6, World, false, |r, _| far(r, &FAR_SMG);
FarPistol:      4, -19.5, 45.0, 420.0, 150, 0.26, 0.03, 0.1, 5, World, false, |r, _| far(r, &FAR_PISTOL);
FarRifle:       4, -18.0, 55.0, 560.0, 155, 0.30, 0.03, 0.1, 7, World, false, |r, _| far(r, &FAR_AR);
FarShotgun:     4, -16.5, 55.0, 520.0, 155, 0.32, 0.03, 0.1, 5, World, false, |r, _| far(r, &FAR_PUMP);
FarTac:         4, -17.5, 55.0, 500.0, 155, 0.28, 0.03, 0.1, 5, World, false, |r, _| far(r, &FAR_TAC);
FarLauncher:    4, -17.5, 55.0, 500.0, 155, 0.28, 0.03, 0.1, 4, World, false, |r, _| far(r, &FAR_LAUNCHER);
FarSniper:      4, -16.0, 80.0, 800.0, 160, 0.35, 0.02, 0.2, 4, World, false, |r, _| far(r, &FAR_SNIPER);
BulletWhiz:     5, -19.0, 2.5, 30.0, 170, 0.05, 0.08, 0.0, 4, World, false, whiz;
Casing:         5, -34.0, 2.0, 14.0, 20, 0.15, 0.06, 0.0, 4, World, false, casing;
ShellHull:      3, -34.0, 2.0, 14.0, 20, 0.15, 0.06, 0.0, 3, World, false, hull;
DryFire:        2, -25.0, 3.0, 25.0, 140, 0.08, 0.02, 0.0, 2, World, false, |r, _| dry(r);
PumpRack:       4, -21.0, 4.0, 45.0, 150, 0.12, 0.02, 0.0, 3, World, false, |r, _| pump_rack(r);
BoltCycle:      4, -21.5, 4.0, 45.0, 150, 0.12, 0.02, 0.0, 2, World, false, |r, _| bolt(r);
MagOutLight:    2, -25.0, 3.0, 32.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| mag_out(r, 1.35);
MagOutRifle:    2, -24.0, 3.0, 36.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| mag_out(r, 1.0);
MagOutHeavy:    2, -23.0, 3.0, 40.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| mag_out(r, 0.72);
MagInLight:     2, -23.5, 3.0, 32.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| mag_in(r, 1.35);
MagInRifle:     2, -22.5, 3.0, 36.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| mag_in(r, 1.0);
MagInHeavy:     2, -21.5, 3.0, 40.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| mag_in(r, 0.72);
ChargeLight:    2, -24.0, 3.0, 32.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| charge(r, 1.35);
ChargeRifle:    2, -23.0, 3.0, 36.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| charge(r, 1.0);
ChargeHeavy:    2, -22.0, 3.0, 40.0, 130, 0.10, 0.02, 0.0, 3, World, false, |r, _| charge(r, 0.72);
ShellInsert:    5, -24.0, 3.0, 34.0, 130, 0.10, 0.03, 0.0, 3, World, false, |r, _| shell_in(r);
SwapGun:        3, -27.0, 2.5, 22.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| swap_gun(r);
SwapSoft:       3, -29.0, 2.5, 16.0, 80, 0.06, 0.04, 0.0, 3, World, false, |r, _| swap_soft(r);
DrawLight:      3, -28.0, 2.5, 20.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| draw(r, 1.5, 0.12, 0);
DrawShot:       3, -26.0, 2.5, 24.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| draw(r, 0.8, 0.22, 1);
DrawHeavy:      3, -26.0, 2.5, 24.0, 90, 0.08, 0.04, 0.0, 3, World, false, |r, _| draw(r, 0.62, 0.28, 0);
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
PlaceWood:      5, -19.0, 5.0, 70.0, 140, 0.10, 0.03, 0.0, 5, World, false, |r, _| place_wood(r);
PlaceBrick:     5, -19.0, 5.0, 70.0, 140, 0.12, 0.03, 0.0, 5, World, false, |r, _| place_brick(r);
PlaceMetal:     5, -19.5, 5.0, 75.0, 140, 0.14, 0.03, 0.0, 5, World, false, |r, _| place_metal(r);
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
StepGrass:      6, -17.5, 8.0, 50.0, 160, 0.04, 0.05, 0.0, 6, World, false, |r, _| step_grass(r);
StepDirt:       6, -17.5, 8.0, 50.0, 160, 0.05, 0.05, 0.0, 6, World, false, |r, _| step_dirt(r);
StepSand:       5, -16.8, 8.0, 46.0, 160, 0.04, 0.05, 0.0, 5, World, false, |r, _| step_grit(r, 0.8, 3400.0);
StepStone:      6, -18.0, 8.0, 54.0, 160, 0.12, 0.05, 0.0, 6, World, false, |r, _| step_stone(r);
StepSnow:       6, -16.6, 8.0, 48.0, 160, 0.03, 0.05, 0.0, 6, World, false, |r, _| step_snow(r);
StepWood:       6, -17.5, 8.0, 56.0, 162, 0.10, 0.05, 0.0, 6, World, false, |r, _| step_wood(r);
StepMetal:      6, -17.5, 8.0, 60.0, 162, 0.16, 0.05, 0.0, 6, World, false, |r, _| step_metal(r);
StepWater:      5, -17.5, 8.0, 54.0, 160, 0.06, 0.06, 0.0, 5, World, false, |r, _| splash(r, 0.32, 0.45);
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
LockerOpen:     2, -18.0, 5.0, 45.0, 180, 0.18, 0.02, 0.3, 3, World, false, |r, _| locker_open(r);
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
GrenadeBounce:  4, -22.0, 4.0, 48.0, 185, 0.10, 0.06, 0.0, 3, World, false, |r, _| nade_bounce(r);
GliderOpen:     2, -17.0, 5.0, 70.0, 170, 0.08, 0.03, 0.3, 4, World, false, |r, _| glider_open(r);
GliderClose:    2, -22.0, 4.0, 40.0, 130, 0.06, 0.03, 0.0, 3, World, false, |r, _| glider_close(r);
TransportHorn:  1, -19.0, 40.0, 700.0, 170, 0.35, 0.0, 0.3, 1, World, false, |r, _| horn(r);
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
LoopLocker:     1, -24.0, 2.2, 22.0, 120, 0.12, 0.0, 0.0, 4, World, true, |r, _| loop_locker(r);
LoopHeart:      1, -18.0, 1.0, 9.0, 225, 0.0, 0.0, 0.0, 1, Cue, true, |r, _| loop_heart(r);
LoopRocket:     1, -16.0, 7.0, 150.0, 170, 0.12, 0.0, 0.0, 3, World, true, |r, _| loop_rocket(r);
LoopWrap:       1, -26.0, 3.0, 24.0, 150, 0.05, 0.0, 0.0, 3, World, true, |r, _| loop_wrap(r);
LoopMedkit:     1, -25.0, 3.0, 24.0, 150, 0.05, 0.0, 0.0, 3, World, true, |r, _| loop_medkit(r);
LoopCharge:     1, -24.0, 3.0, 28.0, 150, 0.08, 0.0, 0.0, 3, World, true, |r, _| loop_charge(r);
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
FuelBell:       4, -14.5, 9.0, 120.0, 215, 0.12, 0.01, 0.2, 3, World, false, |r, _| sandbox::alarm_bell(r);
Fireball:       4, -13.5, 11.0, 200.0, 175, 0.20, 0.04, 0.4, 3, World, false, |r, _| sandbox::fireball(r);
FireOut:        2, -24.0, 4.0, 40.0, 90, 0.08, 0.04, 0.0, 2, World, false, |r, _| sandbox::quenched(r);
Nozzle:         3, -23.0, 4.0, 40.0, 130, 0.08, 0.03, 0.0, 2, World, false, |r, _| sandbox::nozzle(r);
LoopLeak:       1, -22.0, 4.0, 40.0, 140, 0.06, 0.0, 0.0, 4, World, true, |r, _| sandbox::leak(r);
LoopBoil:       1, -18.5, 7.0, 80.0, 180, 0.10, 0.0, 0.0, 4, World, true, |r, _| sandbox::boil(r);
LoopHose:       1, -26.0, 3.0, 26.0, 110, 0.04, 0.0, 0.0, 2, World, true, |r, _| sandbox::hose(r);
// ---- charge pools
PoolIn:         4, -20.0, 4.0, 40.0, 145, 0.06, 0.03, 0.0, 3, World, false, |r, _| sandbox::pool_in(r);
PoolOut:        4, -21.0, 4.0, 40.0, 140, 0.06, 0.03, 0.0, 3, World, false, |r, _| sandbox::pool_out(r);
PoolPulse:      4, -22.5, 5.0, 40.0, 150, 0.12, 0.0, 0.0, 4, World, false, |r, _| sandbox::pool_pulse(r);
CellBurst:      4, -15.5, 5.0, 75.0, 175, 0.14, 0.03, 0.2, 3, World, false, |r, _| sandbox::cell_burst(r);
LoopPool:       1, -27.0, 4.0, 34.0, 100, 0.04, 0.0, 0.0, 4, World, true, |r, _| sandbox::pool_rest(r);
// ---- end of a match
RecapPlace:     4, -22.0, 1.0, 9.0, 250, 0.08, 0.01, 0.0, 1, Cue, false, |r, _| recap::place(r);
RecapTag:       3, -30.0, 1.0, 9.0, 240, 0.0, 0.02, 0.0, 1, Cue, false, |r, _| recap::tag(r);
RecapLine:      6, -26.0, 1.0, 9.0, 245, 0.05, 0.0, 0.0, 2, Cue, false, |r, _| recap::line(r);
RecapDone:      2, -22.0, 1.0, 9.0, 250, 0.12, 0.0, 0.1, 1, Cue, false, |r, _| recap::done(r);
RankUp:         1, -16.5, 1.0, 9.0, 255, 0.16, 0.0, 0.5, 1, Cue, false, |r, _| recap::rank(r, 0);
RankUpAgain:    1, -17.5, 1.0, 9.0, 255, 0.16, 0.0, 0.4, 1, Cue, false, |r, _| recap::rank(r, 1);
RankUpThird:    1, -17.0, 1.0, 9.0, 255, 0.16, 0.0, 0.4, 1, Cue, false, |r, _| recap::rank(r, 2);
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
}
#[path = "sfx_door.rs"] mod door;
#[path = "sfx_recap.rs"] mod recap;
#[path = "sfx_sandbox.rs"] mod sandbox;
#[path = "sfx_water.rs"] mod water;
#[path = "sfx_vehicle.rs"] mod vehicle;
/// Exhaust pulses per second in the low and high engine loops at rate 1, in `VehicleKind` order.
pub const VEHICLE_HZ: [[f32; 2]; 3] = vehicle::HZ;

// ---------------------------------------------------------------- guns
struct Gun { len: f32, f0: f32, sweep: f32, sweep_t: f32, body_t: f32, body: f32, punch_f: f32, punch_t: f32, punch: f32, crack_lo: f32, crack_hi: f32, crack_t: f32, crack: f32, click: f32, gas: f32, mech: f32, mech_f: f32, mech_at: f32, ring: (f32, f32), drive: f32, /// one distinct repeat of the blast: seconds, amount, brightness Hz
    slap: (f32, f32, f32) }
/// hard bright crack on a firm knock, with a steel edge
const AR: Gun = Gun { len: 0.42, f0: 112.0, sweep: 3.4, sweep_t: 0.011, body_t: 0.050, body: 0.50, punch_f: 1150.0, punch_t: 0.036, punch: 0.95, crack_lo: 1900.0, crack_hi: 8600.0, crack_t: 0.024, crack: 1.35, click: 0.5, gas: 0.16, mech: 0.15, mech_f: 2350.0, mech_at: 0.034, ring: (1130.0, 0.14), drive: 1.7, slap: (0.0, 0.0, 0.0) };
/// one huge slow push
const PUMP: Gun = Gun { len: 0.70, f0: 50.0, sweep: 3.8, sweep_t: 0.022, body_t: 0.150, body: 1.05, punch_f: 560.0, punch_t: 0.095, punch: 1.15, crack_lo: 800.0, crack_hi: 4300.0, crack_t: 0.032, crack: 0.75, click: 0.35, gas: 0.34, mech: 0.04, mech_f: 1500.0, mech_at: 0.060, ring: (420.0, 0.08), drive: 2.2, slap: (0.0, 0.0, 0.0) };
/// a bark, a second looser bark on its heels, and shells rattling
const TAC: Gun = Gun { len: 0.5, f0: 84.0, sweep: 3.0, sweep_t: 0.014, body_t: 0.060, body: 1.0, punch_f: 560.0, punch_t: 0.056, punch: 1.35, crack_lo: 900.0, crack_hi: 3600.0, crack_t: 0.018, crack: 0.45, click: 0.4, gas: 0.12, mech: 0.42, mech_f: 1750.0, mech_at: 0.115, ring: (470.0, 0.32), drive: 2.0, slap: (0.066, 0.75, 1500.0) };
/// dry ticking: all edge, no weight, over at once
const SMG: Gun = Gun { len: 0.20, f0: 215.0, sweep: 2.4, sweep_t: 0.005, body_t: 0.013, body: 0.20, punch_f: 2300.0, punch_t: 0.012, punch: 0.55, crack_lo: 3000.0, crack_hi: 11500.0, crack_t: 0.008, crack: 1.1, click: 0.8, gas: 0.03, mech: 0.34, mech_f: 3500.0, mech_at: 0.026, ring: (2150.0, 0.12), drive: 1.4, slap: (0.0, 0.0, 0.0) };
/// round-shouldered snap, answered by a slap off the nearest wall
const PISTOL: Gun = Gun { len: 0.40, f0: 150.0, sweep: 3.0, sweep_t: 0.009, body_t: 0.036, body: 0.85, punch_f: 950.0, punch_t: 0.024, punch: 0.95, crack_lo: 1300.0, crack_hi: 5600.0, crack_t: 0.013, crack: 0.75, click: 0.5, gas: 0.04, mech: 0.05, mech_f: 2750.0, mech_at: 0.024, ring: (1240.0, 0.42), drive: 1.6, slap: (0.150, 0.85, 3600.0) };
/// whip crack over a deep, long shove
const SNIPER: Gun = Gun { len: 0.85, f0: 60.0, sweep: 4.6, sweep_t: 0.014, body_t: 0.140, body: 0.75, punch_f: 820.0, punch_t: 0.085, punch: 1.05, crack_lo: 1900.0, crack_hi: 10500.0, crack_t: 0.048, crack: 1.35, click: 0.9, gas: 0.26, mech: 0.05, mech_f: 2100.0, mech_at: 0.080, ring: (880.0, 0.10), drive: 2.0, slap: (0.0, 0.0, 0.0) };

fn click(r: &mut Rng, hz: f32, ms: f32) -> S { S::noise(ms * 0.006, r).hp(hz).dec(0.00005, ms * 0.001) }
fn gun(r: &mut Rng, g: &Gun) -> S {
    let mut v = |x: f32, j: f32| x * (1.0 + r.range(-j, j));
    let (f0, sw, bt, pf, ct, rf, mf, ma) = (v(g.f0, 0.04), v(g.sweep, 0.08), v(g.body_t, 0.07), v(g.punch_f, 0.08), v(g.crack_t, 0.12), v(g.ring.0, 0.03), v(g.mech_f, 0.05), v(g.mech_at, 0.1));
    let st = g.sweep_t;
    // the low end is mostly noise: a short sine gives the knock, band-limited noise carries the weight, so nothing rings like a drum
    let boom = sine(g.len, |t| f0 * (0.86 + 0.14 * (-t / 0.05).exp() + sw * (-t / st).exp())).dec(0.0003, bt * 0.5).drive(1.8);
    let low = S::noise(g.len, r).lp4(f0 * 2.6).hp(f0 * 0.6).dec(0.0008, bt * 0.95).drive(2.0);
    let push = S::noise(g.len, r).bp(f0 * 1.5, 0.8).swell(bt * 0.5, bt * 0.25, bt * 1.2);
    let punch = S::noise(g.len, r).hp(90.0).vlp(0.9, |t| pf * (0.55 + 1.6 * (-t / 0.012).exp())).dec(0.0003, g.punch_t * 1.25).drive(2.6);
    let crack = S::noise(g.len, r).hp(g.crack_lo).lp4(g.crack_hi).pk(g.crack_lo * 1.7, 1.0, 5.0).dec(0.0001, ct).drive(2.4);
    let gas = S::noise(g.len, r).vbp(0.6, |t| 700.0 + 2600.0 * (-t / 0.05).exp()).swell(0.022, 0.012, g.body_t * 1.9);
    let ring = modal(g.len, &[(rf, 1.0, g.crack_t * 2.2), (rf * 1.71, 0.6, g.crack_t * 1.6), (rf * 2.63, 0.35, g.crack_t)]);
    let mech = body(0.09, r, mf, &[(1.0, 1.0, 0.012), (1.43, 0.8, 0.009), (2.17, 0.6, 0.007), (3.1, 0.35, 0.005)], 0.04).mix(click(r, 2500.0, 1.0), 0.7, 0.0);
    let mech2 = body(0.09, r, mf * 0.78, &[(1.0, 1.0, 0.016), (1.61, 0.7, 0.010), (2.4, 0.5, 0.007)], 0.04);
    let mut s = S::zero(g.len).mix(boom, g.body * 0.95, 0.0).mix(low, g.body * 0.95, 0.0).mix(push, g.body * 0.35, 0.0).mix(punch, g.punch, 0.0).mix(crack, g.crack, 0.0)
        .mix(click(r, 3200.0, 0.8), g.click, 0.0).mix(gas, g.gas, 0.0).mix(ring, g.ring.1, 0.0).drive(g.drive)
        .mix(mech, g.mech, ma).mix(mech2, g.mech * 0.7, ma * if g.slap.1 > 0.6 { 1.35 } else { 2.1 });
    if g.slap.1 > 0.0 { let e = S::noise(0.16, r).lp4(g.slap.2).hp(g.f0).dec(0.003, 0.012 + g.punch_t * 0.5); s = s.mix(e, g.slap.1, g.slap.0) }
    let j = r.range(0.9, 1.1);
    s = s.taps(&[(0.0071 * j, 0.16), (0.0127 * j, 0.11), (0.0213 * j, 0.09), (0.0347 * j, 0.06)], 1800.0);
    s.lo(95.0, -2.0).pk(1900.0, 0.7, 2.5).hi(9000.0, -2.0).cut(g.len).finish(g.len * 0.35)
}
fn launcher(r: &mut Rng) -> S {
    let l = 0.95; let f = r.range(0.96, 1.04);
    // hollow tube "thoomp" then motor ignition hiss
    let tube = modal(l, &[(92.0 * f, 1.0, 0.13), (187.0 * f, 0.75, 0.085), (283.0 * f, 0.45, 0.055), (468.0 * f, 0.22, 0.035)]);
    let kick = sine(l, |t| 50.0 * f * (1.0 + 2.6 * (-t / 0.018).exp())).dec(0.0005, 0.07).drive(1.8);
    let puff = S::noise(l, r).vlp(0.8, |t| 380.0 + 2600.0 * (-t / 0.03).exp()).dec(0.001, 0.10).drive(2.0);
    let ign = S::noise(l, r).vbp(0.7, |t| 700.0 + 2400.0 * smooth(0.05, 0.4, t)).swell(0.20, 0.07, 0.30);
    S::zero(l).mix(tube, 0.9, 0.0).mix(kick, 1.0, 0.0).mix(puff, 0.8, 0.0).mix(ign, 0.42, 0.0).mix(click(r, 1800.0, 2.0), 0.35, 0.0).drive(1.5)
        .taps(&[(0.011, 0.15), (0.023, 0.11), (0.041, 0.07)], 1500.0).cut(l).finish(0.35)
}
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
/// What is left of each gun across a valley. Fine detail is gone out there, so each keeps one habit the ear can hold on to.
struct Far { len: f32, f0: f32, bright: f32, tau: f32, knock: f32, crack: f32, /// seconds between the bullet's crack and the muzzle blast
    gap: f32, /// tube resonance: Hz, amount
    tube: (f32, f32), /// repeats of the blast: seconds, amount, brightness factor
    echo: &'static [(f32, f32, f32)], air: f32 }
/// crack, then a firm knock
const FAR_AR: Far = Far { len: 0.75, f0: 138.0, bright: 1350.0, tau: 0.046, knock: 0.9, crack: 0.60, gap: 0.030, tube: (560.0, 0.12), echo: &[(0.10, 0.30, 0.8), (0.19, 0.18, 0.6)], air: 0.25 };
/// a dry tick, gone at once
const FAR_SMG: Far = Far { len: 0.34, f0: 285.0, bright: 2700.0, tau: 0.015, knock: 0.45, crack: 0.0, gap: 0.0, tube: (1150.0, 0.30), echo: &[], air: 0.05 };
/// a snap answered by one clear slap from the nearest wall
const FAR_PISTOL: Far = Far { len: 0.62, f0: 205.0, bright: 1900.0, tau: 0.026, knock: 0.8, crack: 0.0, gap: 0.0, tube: (820.0, 0.22), echo: &[(0.165, 0.62, 0.8)], air: 0.08 };
/// a door slammed in the hills: nearly all weight
const FAR_PUMP: Far = Far { len: 1.05, f0: 58.0, bright: 430.0, tau: 0.125, knock: 1.1, crack: 0.0, gap: 0.0, tube: (170.0, 0.15), echo: &[(0.21, 0.40, 0.8), (0.40, 0.22, 0.6)], air: 0.45 };
/// a short bark with a second, looser one on its heels
const FAR_TAC: Far = Far { len: 0.60, f0: 98.0, bright: 820.0, tau: 0.044, knock: 0.8, crack: 0.0, gap: 0.0, tube: (390.0, 0.45), echo: &[(0.072, 0.70, 1.35)], air: 0.12 };
/// whip crack, a gap, then a long roll that comes back twice
const FAR_SNIPER: Far = Far { len: 1.42, f0: 78.0, bright: 900.0, tau: 0.095, knock: 0.8, crack: 1.5, gap: 0.085, tube: (300.0, 0.08), echo: &[(0.33, 0.50, 0.8), (0.62, 0.30, 0.6)], air: 0.40 };
/// a hollow tube cough, no crack at all, then the motor
const FAR_LAUNCHER: Far = Far { len: 1.05, f0: 90.0, bright: 330.0, tau: 0.060, knock: 0.7, crack: 0.0, gap: 0.0, tube: (184.0, 1.3), echo: &[(0.26, 0.20, 0.8)], air: 0.10 };
fn far(r: &mut Rng, g: &Far) -> S {
    let j = r.range(0.96, 1.04); let l = g.len; let mut s = S::zero(l);
    if g.crack > 0.0 { s = s.mix(S::noise(0.08, r).hp(900.0).lp(4200.0).dec(0.0004, 0.008), 0.7 * g.crack, 0.0) } // supersonic: arrives before the blast
    let (f0, st) = (g.f0 * j, 0.012); let thump = sine(l * 0.8, |t| f0 * (1.0 + 0.9 * (-t / st).exp())).dec(0.0015, g.tau * 0.8).drive(1.8); let nz = S::noise(l * 0.8, r).lp4(g.bright * j).hp(g.f0 * 0.7).dec(0.0012, g.tau);
    let blast = S::zero(l * 0.8).mix(thump, 0.8 * g.knock, 0.0).mix(nz, 1.25, 0.0).mix(modal(l * 0.8, &[(g.tube.0 * j, 1.0, g.tau * 1.6), (g.tube.0 * 1.52 * j, 0.55, g.tau), (g.tube.0 * 2.55 * j, 0.25, g.tau * 0.6)]), g.tube.1, 0.0);
    s = s.mix(blast, 1.0, g.gap);
    for &(at, k, b) in g.echo { let n = S::noise(0.3, r).lp4(g.bright * b).hp(g.f0 * 0.8).dec(0.006, g.tau * 0.9 + 0.006); s = s.mix(n, k, g.gap + at * r.range(0.95, 1.05)) }
    if g.tube.1 > 1.0 { s = s.mix(S::noise(0.7, r).vbp(0.8, |t| 500.0 + 1300.0 * smooth(0.0, 0.4, t)).swell(0.26, 0.10, 0.18), 0.22, 0.05) }
    s.mix(S::pink(l, r).lp4(g.bright * 0.6).hp(80.0).hold(0.02, 0.0, 0.05 + g.tau * 1.4), g.air, g.gap).cut(l).finish(l * 0.35)
}
fn whiz(r: &mut Rng, v: usize) -> S {
    let l = 0.26; let f = [2100.0, 2700.0, 1750.0, 3200.0, 2400.0][v % 5]; let c = 0.085;
    let snap = S::noise(0.03, r).hp(2200.0).dec(0.0001, 0.003);
    let drop = move |t: f32| f * (1.0 - 0.42 * smooth(c - 0.03, c + 0.05, t));
    let air = S::noise(l, r).vbp(5.0, drop).swell(c, 0.022, 0.050);
    let hiss = S::noise(l, r).hp(4000.0).swell(c, 0.012, 0.028);
    S::zero(l).mix(air, 1.0, 0.0).mix(hiss, 0.3, 0.0).mix(snap, 0.6, c - 0.004).finish(0.06)
}
fn casing(r: &mut Rng, _: usize) -> S {
    let f = r.range(3900.0, 5200.0); let mut s = S::zero(0.42); let mut t = 0.0; let mut dt = r.range(0.07, 0.11); let mut g = 1.0;
    for _ in 0..5 { s = s.mix(body(0.12, r, f, &[(1.0, 1.0, 0.022), (1.52, 0.7, 0.016), (2.31, 0.4, 0.010)], 0.03).mix(click(r, 4000.0, 0.5), 0.3, 0.0), g, t); t += dt; dt *= 0.62; g *= 0.55; }
    s.finish(0.08)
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
fn dry(r: &mut Rng) -> S { S::zero(0.16).mix(clack(r, 1.7, 0.7), 1.0, 0.0).mix(clack(r, 2.5, 0.5), 0.35, 0.045).finish(0.04) }
fn pump_rack(r: &mut Rng) -> S {
    let j = r.range(0.95, 1.05);
    S::zero(0.46).mix(clack(r, 0.80, 1.0), 0.55, 0.0).mix(slide(r, 0.10, 1300.0, 2300.0), 0.42, 0.008).mix(clack(r, 0.66, 1.3), 0.95, 0.105 * j)
        .mix(slide(r, 0.09, 2300.0, 1400.0), 0.40, 0.175 * j).mix(clack(r, 0.58, 1.4), 1.1, 0.262 * j).mix(sine(0.1, |_| 118.0).dec(0.001, 0.022), 0.5, 0.263 * j).drive(1.3).finish(0.1)
}
fn bolt(r: &mut Rng) -> S {
    S::zero(0.78).mix(clack(r, 1.15, 1.2), 0.7, 0.0).mix(slide(r, 0.13, 1500.0, 2900.0), 0.38, 0.085).mix(clack(r, 0.85, 1.6), 0.9, 0.215)
        .mix(body(0.2, r, 3300.0, &[(1.0, 1.0, 0.03), (1.5, 0.6, 0.02)], 0.03), 0.18, 0.23).mix(slide(r, 0.12, 2800.0, 1500.0), 0.36, 0.34).mix(clack(r, 0.75, 1.3), 1.0, 0.465).mix(clack(r, 1.0, 0.9), 0.75, 0.575).drive(1.3).finish(0.12)
}
fn mag_out(r: &mut Rng, k: f32) -> S { S::zero(0.32).mix(clack(r, 1.5 * k, 0.8), 0.7, 0.0).mix(slide(r, 0.085, 1900.0 * k, 1100.0 * k), 0.5, 0.030).mix(sine(0.08, |_| 210.0 * k).dec(0.001, 0.016), 0.4, 0.115).mix(clack(r, 0.9 * k, 0.6), 0.4, 0.118).finish(0.08) }
fn mag_in(r: &mut Rng, k: f32) -> S { S::zero(0.26).mix(slide(r, 0.06, 1100.0 * k, 1700.0 * k), 0.38, 0.0).mix(clack(r, 0.72 * k, 1.0), 1.0, 0.062).mix(sine(0.1, |_| 140.0 * k).dec(0.001, 0.025), 0.6, 0.063).drive(1.25).finish(0.08) }
/// bolt drawn and let go: the last beat of a reload
fn charge(r: &mut Rng, k: f32) -> S { S::zero(0.30).mix(slide(r, 0.05, 1600.0 * k, 2600.0 * k), 0.40, 0.0).mix(clack(r, 1.12 * k, 1.5), 0.95, 0.055).mix(clack(r, 1.6 * k, 1.0), 0.3, 0.082).drive(1.25).finish(0.1) }
fn shell_in(r: &mut Rng) -> S { S::zero(0.24).mix(slide(r, 0.05, 900.0, 1500.0), 0.5, 0.0).mix(clack(r, 1.0, 0.7), 0.9, 0.052).mix(sine(0.07, |_| 230.0).dec(0.001, 0.014), 0.5, 0.052).mix(clack(r, 1.9, 0.6), 0.35, 0.085).finish(0.06) }
fn cloth(r: &mut Rng, secs: f32, f: f32) -> S { let w = r.range(24.0, 38.0); let p = r.f() * TAU; S::pink(secs, r).hp(300.0).lp(f).map(move |t, x| { let u = t / secs; x * (std::f32::consts::PI * u).sin().max(0.0) * (0.65 + 0.35 * (TAU * w * t + p).sin()) }) }
fn swap_gun(r: &mut Rng) -> S { S::zero(0.3).mix(cloth(r, 0.2, 3200.0), 0.7, 0.0).mix(clack(r, 1.1, 0.7), 0.55, 0.10).mix(clack(r, 1.45, 0.6), 0.42, 0.155).finish(0.08) }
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
fn edit_confirm(r: &mut Rng) -> S { S::zero(0.36).mix(swing(r).cut(0.25), 0.55, 0.0).mix(clack(r, 0.9, 1.0), 1.0, 0.085).mix(wood(r, 260.0, 0.2, 0.8), 0.7, 0.085).mix(blip(880.0, 0.045, 0.3), 0.32, 0.088).mix(blip(1174.7, 0.05, 0.3), 0.32, 0.125).finish(0.12) }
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
fn glider_open(r: &mut Rng) -> S {
    // ribs snapping out in sequence, then the canopy fills with a deep fabric "whump"
    let mut s = S::zero(0.95); for i in 0..5 { let k = 0.9 + 0.14 * i as f32; s = s.mix(clack(r, k, 0.9), 0.5 + 0.06 * i as f32, 0.026 * i as f32) }
    let whump = S::noise(0.5, r).vlp(0.8, |t| 260.0 + 2200.0 * (-t / 0.05).exp()).hold(0.006, 0.02, 0.09).drive(2.0);
    s.mix(whump, 1.0, 0.15).mix(thud(72.0, 0.09, 0.4), 0.9, 0.155).mix(cloth(r, 0.45, 3200.0), 0.42, 0.2).mix(clack(r, 0.6, 1.2), 0.5, 0.3).finish(0.3)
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
/// salvage locker: soft steel hum with a slow scanner tick so it can be hunted by ear
fn loop_locker(r: &mut Rng) -> S {
    let l = 2.4; let w = move |t: f32, k: f32| (t * cyc((k * l).round(), l)).sin();
    let hum = S::zero(l).map(|t, _| (w(t, 146.8) + 0.7 * w(t, 220.0) * (0.7 + 0.3 * (t * cyc(1.0, l)).sin()) + 0.5 * w(t, 293.7) + 0.35 * w(t, 441.0) * (0.6 + 0.4 * (t * cyc(2.0, l)).sin()) + 0.22 * w(t, 880.0) * (0.5 + 0.5 * (t * cyc(1.0, l) + 2.0).sin())) * (0.85 + 0.15 * (t * cyc(3.0, l)).sin()));
    let air = looped(S::noise(l + 0.3, r).bp(2400.0, 1.2), 0.3);
    let mut o = S::zero(l).mix(hum, 0.55, 0.0).mix(air, 0.10, 0.0); let n = o.0.len();
    for (at, m, g) in [(0.1, 81.0, 0.5), (0.4, 88.0, 0.36), (1.3, 81.0, 0.42), (1.6, 86.0, 0.3)] { let f = NOTE(m); let s = modal(0.6, &[(f, 1.0, 0.10), (f * 2.01, 0.4, 0.06)]).map(|t, x| x * smooth(0.0, 0.004, t)).norm(); for (i, x) in s.0.iter().enumerate() { o.0[(ns(at) + i) % n] += x * g } }
    o
}
fn loop_heart(_: &mut Rng) -> S { let b = |f: f32| sine(0.3, move |t| f * (1.0 + 0.7 * (-t / 0.02).exp())).dec(0.008, 0.055).drive(2.5); let mut s = S::zero(0.86).mix(b(58.0), 1.0, 0.03).mix(b(68.0), 0.7, 0.27).lp(420.0); s.0.truncate(ns(0.86)); s.map(|t, x| x * smooth(0.86, 0.80, t)) }
fn loop_rocket(r: &mut Rng) -> S { let l = 3.0; let a = looped(S::noise(l + X, r).hp(120.0).lp(1300.0), X).norm(); let b = looped(S::noise(l + X, r).bp(3800.0, 0.6), X).norm(); a.map(|t, x| x * (0.8 + 0.25 * (t * cyc(75.0, l)).sin())).drive(1.8).mix(b, 0.35, 0.0) }
fn wraps(r: &mut Rng, l: f32, ev: Vec<(f32, S, f32)>) -> S { let mut o = vec![0.0; ns(l)]; let n = o.len(); for (at, s, g) in ev { let s = s.norm(); for (i, x) in s.0.iter().enumerate() { o[(ns(at) + i) % n] += x * g } } let _ = r; S(o) }
fn loop_wrap(r: &mut Rng) -> S {
    let mut ev = vec![]; for i in 0..4 { let t = 0.1 + i as f32 * 0.55; let c = cloth(r, 0.30, 4200.0); ev.push((t, c, 0.8)); let rip = S::noise(0.09, r).bp(2600.0, 0.8).map(|t, x| x * (0.5 + 0.5 * (TAU * 95.0 * t).sin())).dec(0.004, 0.03); if i % 2 == 1 { ev.push((t + 0.32, rip, 0.6)) } } wraps(r, 2.2, ev)
}
fn loop_medkit(r: &mut Rng) -> S {
    let mut ev = vec![]; for i in 0..3 { let t = 0.05 + i as f32 * 0.9; ev.push((t, clack(r, 1.6, 0.8), 0.5)); ev.push((t + 0.12, clack(r, 2.1, 0.7), 0.35)); ev.push((t + 0.3, cloth(r, 0.35, 3400.0), 0.7)); ev.push((t + 0.68, S::noise(0.12, r).hp(3000.0).dec(0.02, 0.03), 0.3)) } wraps(r, 2.7, ev)
}
fn loop_charge(r: &mut Rng) -> S {
    // charge cell discharging into the suit: bubbling ring-modulated tone
    let l = 2.0; let hum = S::zero(l).map(|t, _| { let w = |k: f32| (t * cyc(k, l)).sin(); (w(440.0) + 0.5 * w(880.0) + 0.35 * w(1324.0)) * (0.55 + 0.45 * w(18.0)) * (0.8 + 0.2 * w(2.0)) });
    let mut ev = vec![]; for i in 0..16 { let f = r.range(700.0, 1700.0); ev.push((i as f32 * 0.125 + r.range(0.0, 0.05), sine(0.09, move |t| f * (1.0 + 5.0 * t)).dec(0.004, 0.018), r.range(0.3, 0.8))) }
    wraps(r, l, ev).mix(hum, 0.5, 0.0).mix(looped(S::noise(l + 0.3, r).hp(3500.0), 0.3), 0.06, 0.0)
}
