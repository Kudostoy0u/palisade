//! Material library: one texture-array layer per material. `color` in the vertex multiplies the albedo,
//! so most textures are authored near-neutral/bright and tinted by vertex colour (or have own colour where noted).
macro_rules! mats { ($($n:ident = $tile:expr, $metal:expr, $flags:expr;)*) => {
    #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)] #[repr(u8)] pub enum Mat { $($n),* }
    pub const MATS: &[MatInfo] = &[$(MatInfo { mat: Mat::$n, name: stringify!($n), tile_m: $tile, metallic: $metal, flags: $flags }),*];
} }
/// `tile_m`: metres covered by one texture repeat (uv 1.0). Mesh toolkit uses it for box/cylinder UVs.
#[derive(Clone, Copy, Debug)]
pub struct MatInfo { pub mat: Mat, pub name: &'static str, pub tile_m: f32, pub metallic: f32, pub flags: u32 }
pub const M_CUTOUT: u32 = 1;   // albedo.a is coverage (alpha test, two-sided); otherwise albedo.a is height
pub const M_FOLIAGE: u32 = 2;  // wrap/translucent lighting, wind
pub const M_GLASS: u32 = 4;    // alpha blended, reflective
pub const M_EMISSIVE: u32 = 8; // vertex colour is emitted
pub const M_SKIN: u32 = 16;    // soft wrap lighting
pub const M_OWNCOLOR: u32 = 32;// texture carries its own hue; tint with near-white
mats! {
    Flat = 1.0, 0.0, 0;            // plain painted surface, faint brush variation only
    Grass = 4.0, 0.0, M_OWNCOLOR;  Meadow = 4.0, 0.0, M_OWNCOLOR; Dirt = 3.0, 0.0, M_OWNCOLOR; Sand = 4.0, 0.0, M_OWNCOLOR;
    Rock = 5.0, 0.0, M_OWNCOLOR;   Snow = 5.0, 0.0, M_OWNCOLOR; Gravel = 2.5, 0.0, M_OWNCOLOR; Asphalt = 4.0, 0.0, M_OWNCOLOR;
    Farmland = 4.0, 0.0, M_OWNCOLOR; // ploughed furrows along V
    Concrete = 3.0, 0.0, 0; Brick = 2.0, 0.0, M_OWNCOLOR; BrickPainted = 2.0, 0.0, 0; StoneBlock = 2.5, 0.0, M_OWNCOLOR;
    WoodPlanks = 2.0, 0.0, 0; WoodRough = 2.0, 0.0, 0; WoodPainted = 2.0, 0.0, 0; WoodFloor = 2.0, 0.0, 0; // planks run along V
    Bark = 1.5, 0.0, 0; 
    Leaves = 1.0, 0.0, M_CUTOUT|M_FOLIAGE;  // full 0..1 card: a rounded cluster of broad leaves
    Needles = 1.0, 0.0, M_CUTOUT|M_FOLIAGE; // full 0..1 card: conifer branch, stem at uv v=1 -> tip v=0
    Fern = 1.0, 0.0, M_CUTOUT|M_FOLIAGE;    // full card: tuft of fronds/tall grass rooted at v=1
    Flower = 1.0, 0.0, M_CUTOUT|M_FOLIAGE;  // full card: flowers on stems rooted at v=1, petals white (tint)
    Shingle = 2.0, 0.0, 0; RoofTile = 2.0, 0.0, 0; Siding = 2.0, 0.0, 0; Plaster = 3.0, 0.0, 0; Wallpaper = 2.0, 0.0, 0;
    TileFloor = 2.0, 0.0, 0; Carpet = 2.0, 0.0, 0;
    MetalPanel = 2.0, 0.7, 0; Corrugated = 2.0, 0.6, 0; MetalPainted = 2.0, 0.1, 0; MetalBare = 1.0, 0.9, 0;
    Fabric = 0.5, 0.0, 0; Knit = 0.4, 0.0, 0; Leather = 0.5, 0.0, 0; Skin = 1.0, 0.0, M_SKIN; Hair = 0.3, 0.0, 0;
    Plastic = 1.0, 0.0, 0; Rubber = 0.5, 0.0, 0; Glass = 2.0, 0.0, M_GLASS; Emissive = 1.0, 0.0, M_EMISSIVE;
    GunMetal = 0.4, 0.75, 0; GunPolymer = 0.4, 0.0, 0; Hay = 1.5, 0.0, M_OWNCOLOR;
    BuildWood = 5.0, 0.0, M_OWNCOLOR; BuildBrick = 5.0, 0.0, M_OWNCOLOR; BuildMetal = 5.0, 0.35, M_OWNCOLOR; // player structures
    // ground skirts, u along the edge (tiles), v = 0 against the wall / road / cliff, v = 1 ragged outer side; lay 2-3 cm above the terrain
    EdgeSoil = 2.0, 0.0, M_CUTOUT|M_OWNCOLOR; EdgeGravel = 2.0, 0.0, M_CUTOUT|M_OWNCOLOR; EdgeScree = 2.0, 0.0, M_CUTOUT|M_OWNCOLOR;
    // region surfaces (docs/REGIONS.md). Strips: u along the road, 4 m per repeat, every piece joins every other; lay 2-3 cm above the terrain
    RutTrack = 4.0, 0.0, M_CUTOUT|M_OWNCOLOR;    // one wheel rut, 1 m wide: three variants at v 0, 0.25, 0.5 and at v 0.75 one that fades out towards u = 1; lay two rows 1.6 m apart
    EdgeAsphalt = 4.0, 0.0, M_CUTOUT|M_OWNCOLOR; // broken road side, 0.75 m deep, at v 0 and 0.1875; half a broken road end, 2.5 m deep, at v 0.375 (u 0 outer corner, u 1 middle: mirror the other half). Lowest v touches the tar
    Stubble = 4.0, 0.0, M_OWNCOLOR; Setts = 2.0, 0.0, M_OWNCOLOR; SlateSlab = 3.0, 0.0, M_OWNCOLOR; LeafLitter = 4.0, 0.0, M_OWNCOLOR; // stubble rows run along V
    WetMud = 3.0, 0.0, M_OWNCOLOR; SaltCrust = 4.0, 0.0, M_OWNCOLOR; Cinder = 3.0, 0.0, M_OWNCOLOR; Ice = 5.0, 0.0, M_OWNCOLOR; ShellPavement = 3.0, 0.0, M_OWNCOLOR;
    EdgeLitter = 2.0, 0.0, M_CUTOUT;             // leaves or straw by tint, like the other Edge strips
    RoadWear = 4.0, 0.0, M_CUTOUT|M_OWNCOLOR;    // on tar only, lay 1 cm above: worn wheel line v 0..0.25, crack with weeds v 0.25..0.5 (both run along u); below, repairs: u 0..0.6 v 0.5..1 large, u 0.6..1 v 0.5..0.76 small, u 0.6..1 v 0.76..1 pothole
}
impl Mat {
    pub fn info(self) -> &'static MatInfo { &MATS[self as usize] }
    pub fn from_u8(i: u8) -> Mat { MATS[(i as usize).min(MATS.len() - 1)].mat }
}
/// Output of pal_textures. Both arrays are BC7 (mode 6), `mips` levels, laid out layer-major: for layer { for mip { blocks } }.
/// albedo: sRGB RGB + A(height, or coverage for M_CUTOUT). nrm: R,G = tangent normal xy (0.5 = flat, +G = +V up in texture space), B = roughness, A = AO.
pub struct MaterialTextures { pub size: u32, pub mips: u32, pub layers: u32, pub albedo: Vec<u8>, pub nrm: Vec<u8> }
