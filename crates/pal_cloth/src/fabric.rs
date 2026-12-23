//! What a cloth is made of. Real units where they matter, so a new preset can start from a fabric on a table.
/// Tune in this order: `mass`, `air`, `bend`, then the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fabric {
    /// areal density, kg/m2 (shirt 0.12, canvas 0.45, coat wool 0.75, leather 1.0)
    pub mass: f32,
    /// how much of the physical air force acts, 0..1. Real wool would fly level at a sprint; heavy cloth on screen wants about a third
    pub air: f32,
    /// resistance to folding, N/m across two cells: sets how broad folds are
    pub bend: f32,
    /// memory of the folds it was posed with, N/m across two cells: 0 = none, 30 = pressed pleats
    pub pleat: f32,
    /// diagonal stiffness, N/m: low drapes and slips on the bias, high keeps its shape like oilskin
    pub shear: f32,
    /// speed loss against the body, 1/s
    pub damp: f32,
    /// internal friction, 1/s: kills ripples between neighbours but not the swing of the whole cloth
    pub calm: f32,
    /// against the body, 0..1
    pub friction: f32,
    /// standing distance from the body, m (half the drawn thickness plus what is worn underneath)
    pub gap: f32,
    /// flutter strength relative to the airflow
    pub flutter: f32,
    /// extra weight in the last row (rolled hem, hem cord), times the row's own mass
    pub hem: f32,
}
impl Fabric {
    pub const WOOL: Fabric = Fabric { mass: 0.80, air: 0.36, bend: 5.0, pleat: 12.0, shear: 60.0, damp: 0.55, calm: 16.0, friction: 0.45, gap: 0.012, flutter: 0.30, hem: 0.9 };
    pub const CANVAS: Fabric = Fabric { mass: 0.50, air: 0.32, bend: 6.0, pleat: 14.0, shear: 140.0, damp: 0.60, calm: 13.0, friction: 0.35, gap: 0.010, flutter: 0.38, hem: 0.7 };
    pub const OILSKIN: Fabric = Fabric { mass: 0.62, air: 0.36, bend: 10.0, pleat: 8.0, shear: 220.0, damp: 0.60, calm: 18.0, friction: 0.20, gap: 0.010, flutter: 0.45, hem: 0.4 };
    pub const SILK: Fabric = Fabric { mass: 0.09, air: 0.22, bend: 0.12, pleat: 0.0, shear: 4.0, damp: 0.80, calm: 4.0, friction: 0.15, gap: 0.006, flutter: 0.70, hem: 0.2 };
    pub const LEATHER: Fabric = Fabric { mass: 1.10, air: 0.40, bend: 22.0, pleat: 0.0, shear: 420.0, damp: 0.75, calm: 24.0, friction: 0.40, gap: 0.011, flutter: 0.16, hem: 0.1 };
    pub const ROPE: Fabric = Fabric { mass: 1.40, air: 0.15, bend: 1.2, pleat: 0.0, shear: 30.0, damp: 0.90, calm: 12.0, friction: 0.50, gap: 0.010, flutter: 0.10, hem: 0.0 };
}
