//! The one humanoid skeleton. Bind pose: standing, facing -Z, arms ~40 deg down from horizontal (A-pose), feet at y=0, 1.82 m tall.
//! +X is the character's RIGHT. All joints have identity bind rotation in model space, so local rotations are in model axes.
use glam::*;
macro_rules! joints { ($($n:ident $par:expr, $x:expr, $y:expr, $z:expr;)*) => {
    #[allow(non_camel_case_types)] #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)] #[repr(u8)] pub enum J { $($n),* }
    /// (name, parent index or -1, bind position in MODEL space)
    pub const JOINTS: &[(&str, i8, Vec3)] = &[$((stringify!($n), $par, Vec3::new($x, $y, $z))),*];
} }
joints! {
    Root -1, 0.0, 0.0, 0.0;
    Hips 0, 0.0, 0.98, 0.0;
    Spine 1, 0.0, 1.10, 0.0;
    Chest 2, 0.0, 1.26, 0.005;
    Neck 3, 0.0, 1.50, 0.015;
    Head 4, 0.0, 1.59, 0.0;
    ClavL 3, -0.04, 1.45, 0.0;  UpArmL 6, -0.19, 1.44, 0.01; ForeArmL 7, -0.40, 1.262, 0.015; HandL 8, -0.60, 1.094, 0.0; FingersL 9, -0.672, 1.034, -0.005; Fingers2L 10, -0.70, 1.01, -0.005; ThumbL 9, -0.625, 1.055, -0.04;
    ClavR 3, 0.04, 1.45, 0.0;   UpArmR 13, 0.19, 1.44, 0.01; ForeArmR 14, 0.40, 1.262, 0.015; HandR 15, 0.60, 1.094, 0.0; FingersR 16, 0.672, 1.034, -0.005; Fingers2R 17, 0.70, 1.01, -0.005; ThumbR 16, 0.625, 1.055, -0.04;
    ThighL 1, -0.10, 0.94, 0.0; ShinL 20, -0.11, 0.51, -0.005; FootL 21, -0.115, 0.09, 0.02; ToeL 22, -0.12, 0.03, -0.11;
    ThighR 1, 0.10, 0.94, 0.0;  ShinR 24, 0.11, 0.51, -0.005;  FootR 25, 0.115, 0.09, 0.02;  ToeR 26, 0.12, 0.03, -0.11;
    // secondary motion: scarf/coat-tail/ponytail style dangles (use what the outfit needs)
    Back1 3, 0.0, 1.30, 0.16; Back2 28, 0.0, 1.02, 0.19; Back3 29, 0.0, 0.74, 0.21;
    HairA 5, 0.0, 1.72, 0.12;
    // weapon grip socket: child of right hand; weapon meshes attach here pointing -Z
    Weapon 16, 0.655, 1.045, -0.02;
    // the trigger finger on its own; for anything but a gun it turns with FingersR and Fingers2R (the animator does that)
    IndexR 16, 0.672, 1.034, -0.005; Index2R 33, 0.70, 1.01, -0.005;
}
pub const JN: usize = JOINTS.len();
