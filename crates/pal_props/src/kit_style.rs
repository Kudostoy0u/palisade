//! Palettes for the six building styles (docs/ART_BIBLE.md section 4).
use super::geo::*;
use pal_core::material::Mat::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum St { Suburb, Brick, Barn, Modern, Industrial, Cabin }
pub const STYLES: [(St, &str); 6] = [(St::Suburb, "suburb"), (St::Brick, "brick"), (St::Barn, "barn"), (St::Modern, "modern"), (St::Industrial, "industrial"), (St::Cabin, "cabin")];

#[derive(Clone, Copy)]
pub struct Pal {
    pub st: St,
    /// main exterior cladding (tintable) and its flat far-LOD version
    pub ext: Paint, pub far: Paint,
    pub trim: Paint, pub frame: Paint, pub accent: Paint, pub base: Paint,
    pub wall_in: Paint, pub low_in: Paint, pub trim_in: Paint,
    pub floor: Paint, pub ceil: Paint, pub beam: Paint,
    pub roof: Paint, pub roof_far: Paint, pub ridge: Paint, pub found: Paint, pub stone: Paint,
    /// raw structure seen at open panel ends
    pub raw: Paint, pub glass: Paint,
    /// front door leaf
    pub door: Paint,
}
pub const CORAL: Paint = fixed(MetalPainted, 238, 99, 69);
pub const CREAM: Paint = fixed(Flat, 244, 235, 211);
pub const INK: Paint = fixed(MetalPainted, 61, 79, 115);
pub const DARK: Paint = fixed(MetalPainted, 66, 74, 92);

/// Value rule for rooms (docs/ORDERS.md row 6): floors near L* 43, walls 77 or more, so player builds (metal 54, wood 61, brick 68) stand out from both.
/// `kit_buildings values` prints and checks the numbers.
/// Factory palette (finish 0) with roles attached.
pub fn pal(st: St) -> Pal { roles(base_pal(st)) }
fn base_pal(st: St) -> Pal {
    let glass = fixed(Glass, 186, 218, 222); let raw = fixed(WoodRough, 201, 166, 122); let honey = fixed(WoodFloor, 131, 109, 76);
    match st {
        St::Suburb => Pal { st, ext: prim(Siding, 248, 237, 212), far: prim(Siding, 242, 231, 207), trim: CREAM, frame: CREAM, accent: fixed(WoodPainted, 62, 98, 122), base: CREAM,
            wall_in: fixed(Wallpaper, 255, 252, 238), low_in: fixed(Flat, 234, 224, 202), trim_in: fixed(Flat, 255, 252, 244), floor: honey, ceil: fixed(Plaster, 255, 252, 244), beam: raw,
            roof: prim(Shingle, 116, 112, 146), roof_far: prim(Shingle, 110, 106, 139), ridge: prim(Shingle, 104, 100, 133), found: fixed(Concrete, 196, 190, 178), stone: fixed(Concrete, 214, 206, 190), raw, glass, door: prim(WoodPainted, 238, 99, 69) },
        St::Brick => Pal { st, ext: prim(Brick, 255, 246, 238), far: prim(Brick, 250, 242, 234), trim: fixed(Concrete, 232, 219, 188), frame: fixed(WoodPainted, 46, 156, 152), accent: fixed(WoodPainted, 46, 156, 152), base: fixed(Concrete, 214, 200, 170),
            wall_in: fixed(Plaster, 252, 241, 216), low_in: fixed(Flat, 150, 192, 182), trim_in: fixed(Flat, 84, 134, 128), floor: fixed(WoodFloor, 148, 118, 76), ceil: fixed(Plaster, 254, 248, 234), beam: fixed(WoodRough, 168, 124, 86),
            roof: prim(RoofTile, 208, 108, 72), roof_far: prim(RoofTile, 200, 104, 70), ridge: prim(RoofTile, 190, 94, 62), found: fixed(StoneBlock, 236, 226, 208), stone: fixed(Concrete, 226, 212, 180), raw: fixed(Brick, 235, 225, 215), glass, door: prim(WoodPainted, 46, 156, 152) },
        St::Barn => Pal { st, ext: prim(WoodPainted, 182, 72, 60), far: prim(WoodPainted, 178, 72, 60), trim: CREAM, frame: CREAM, accent: fixed(WoodPainted, 158, 58, 50), base: CREAM,
            wall_in: fixed(WoodRough, 255, 248, 232), low_in: fixed(WoodRough, 255, 248, 232), trim_in: fixed(WoodRough, 182, 142, 102), floor: fixed(WoodPlanks, 138, 122, 94), ceil: fixed(WoodRough, 244, 218, 180), beam: fixed(WoodRough, 178, 134, 92),
            roof: prim(Corrugated, 176, 190, 196), roof_far: prim(Corrugated, 172, 186, 192), ridge: prim(MetalPainted, 158, 172, 180), found: fixed(StoneBlock, 224, 220, 214), stone: fixed(StoneBlock, 224, 220, 214), raw, glass, door: prim(WoodPainted, 182, 72, 60) },
        St::Modern => Pal { st, ext: prim(Plaster, 246, 240, 226), far: prim(Plaster, 243, 237, 223), trim: DARK, frame: DARK, accent: fixed(WoodPlanks, 192, 142, 94), base: DARK,
            wall_in: fixed(Plaster, 254, 250, 240), low_in: fixed(Plaster, 254, 250, 240), trim_in: fixed(WoodPlanks, 192, 142, 94), floor: fixed(TileFloor, 122, 116, 108), ceil: fixed(Plaster, 255, 253, 246), beam: fixed(WoodPlanks, 192, 142, 94),
            roof: prim(MetalPainted, 92, 102, 124), roof_far: prim(MetalPainted, 90, 100, 122), ridge: prim(MetalPainted, 80, 90, 110), found: fixed(Concrete, 206, 200, 188), stone: fixed(Concrete, 206, 200, 188), raw: fixed(Concrete, 214, 208, 196), glass: fixed(Glass, 168, 208, 218), door: prim(WoodPlanks, 192, 142, 94) },
        St::Industrial => Pal { st, ext: prim(Corrugated, 96, 172, 170), far: prim(Corrugated, 94, 168, 166), trim: DARK, frame: DARK, accent: CORAL, base: fixed(Concrete, 200, 192, 178),
            wall_in: fixed(Corrugated, 252, 248, 236), low_in: fixed(Concrete, 226, 220, 206), trim_in: fixed(MetalPainted, 216, 160, 60), floor: fixed(Concrete, 134, 127, 116), ceil: fixed(Corrugated, 238, 234, 222), beam: fixed(MetalPainted, 72, 120, 126),
            roof: prim(Corrugated, 238, 228, 204), roof_far: prim(Corrugated, 232, 222, 198), ridge: prim(MetalPainted, 220, 210, 186), found: fixed(Concrete, 192, 186, 172), stone: fixed(Concrete, 200, 192, 178), raw: fixed(MetalPainted, 120, 130, 136), glass, door: prim(MetalPainted, 82, 156, 156) },
        St::Cabin => Pal { st, ext: prim(WoodRough, 196, 138, 80).horiz(), far: prim(WoodRough, 186, 132, 78).horiz(), trim: fixed(WoodRough, 150, 104, 64), frame: fixed(WoodPainted, 236, 176, 66), accent: fixed(WoodPainted, 226, 166, 60), base: fixed(WoodRough, 150, 104, 64),
            wall_in: fixed(WoodPainted, 246, 237, 218).horiz(), low_in: fixed(WoodPainted, 246, 237, 218).horiz(), trim_in: fixed(WoodRough, 160, 114, 70), floor: fixed(WoodPlanks, 146, 122, 82), ceil: fixed(WoodPlanks, 248, 218, 176), beam: fixed(WoodRough, 156, 108, 66),
            roof: prim(Shingle, 136, 116, 100), roof_far: prim(Shingle, 128, 110, 95), ridge: prim(WoodRough, 124, 94, 70), found: fixed(StoneBlock, 206, 214, 196), stone: fixed(StoneBlock, 206, 214, 196), raw: fixed(WoodRough, 216, 178, 128), glass, door: prim(WoodPlanks, 176, 124, 76) },
    }
}
pub const CHINK: Paint = fixed(Plaster, 222, 208, 180);

/// Paint finishes per style. 0 is the plain mesh name; 1..=3 are the `.b`, `.c`, `.d` meshes.
pub const FINISHES: u8 = 4;
/// Cabin only, mesh suffix `.e`: silver timber with dusk blue shutters for the region water. Never chosen by [`super::scheme`], a place has to ask for it.
pub const RIVER: u8 = 4;
pub fn pick(cabin: bool, finish: u8) -> u8 { if cabin && finish == RIVER { RIVER } else { finish % FINISHES } }
pub const FINISH_NAMES: [(St, [&str; 4]); 6] = [(St::Suburb, ["cream", "harbour blue", "peach", "mint"]), (St::Brick, ["rose brick", "limewashed", "ochre wash", "seafoam wash"]), (St::Barn, ["oxblood", "straw", "silvered", "sage"]),
    (St::Modern, ["warm white", "clay", "ink", "lichen"]), (St::Industrial, ["sea-teal", "mustard", "cream", "plum"]), (St::Cabin, ["honey", "walnut", "moss", "driftwood"])];
/// Palette of a finish: wall, shutters, window frames, door, room colours and roof change together.
pub fn pal_finish(st: St, finish: u8) -> Pal {
    let mut p = base_pal(st); let f = pick(st == St::Cabin, finish); if f == 0 { return roles(p) }
    let ext = |p: &mut Pal, m, r, g, b| { p.ext = Paint { h: p.ext.h, ..prim(m, r, g, b) }; p.far = p.ext.k(0.975) }; let roof = |p: &mut Pal, r: u8, g: u8, b: u8| { p.roof.col = [r, g, b]; p.roof_far.col = p.roof.k(0.95).col; p.ridge.col = p.roof.k(0.9).col };
    match (st, f) {
        (St::Suburb, 1) => { ext(&mut p, Siding, 138, 174, 200); p.accent.col = [58, 74, 112]; p.door.col = [230, 166, 66]; p.wall_in.col = [222, 236, 244]; p.low_in.col = [204, 220, 230]; roof(&mut p, 136, 122, 118) }
        (St::Suburb, 2) => { ext(&mut p, Siding, 246, 190, 154); p.accent.col = [48, 134, 136]; p.door.col = [62, 98, 126]; p.wall_in.col = [255, 232, 212]; p.low_in.col = [246, 218, 196] }
        (St::Suburb, _) => { ext(&mut p, Siding, 178, 214, 186); p.accent.col = [86, 112, 100]; p.door.col = [226, 92, 66]; p.wall_in.col = [226, 242, 226]; p.low_in.col = [206, 226, 208]; roof(&mut p, 92, 114, 126) }
        (St::Brick, 1) => { ext(&mut p, BrickPainted, 242, 231, 206); p.accent.col = [62, 80, 118]; p.frame.col = [62, 80, 118]; p.door.col = [232, 98, 70]; p.low_in.col = [168, 190, 212]; p.trim_in.col = [92, 114, 150]; p.wall_in.col = [250, 244, 226]; p.trim.col = [150, 160, 176]; p.base.col = [132, 142, 158]; roof(&mut p, 120, 122, 142) }
        (St::Brick, 2) => { ext(&mut p, BrickPainted, 230, 180, 104); p.trim.col = [166, 98, 80]; p.base.col = [150, 92, 76]; p.accent.col = [70, 92, 110]; p.frame.col = [244, 235, 211]; p.door.col = [70, 92, 110]; p.low_in.col = [226, 196, 132]; p.trim_in.col = [184, 138, 74]; p.wall_in.col = [255, 244, 218]; roof(&mut p, 110, 112, 124) }
        (St::Brick, _) => { ext(&mut p, BrickPainted, 162, 198, 192); p.accent.col = [230, 104, 78]; p.frame.col = [244, 235, 211]; p.door.col = [230, 104, 78]; p.low_in.col = [238, 184, 160]; p.trim_in.col = [190, 104, 82]; p.wall_in.col = [255, 240, 222]; p.trim.col = [246, 242, 230]; p.base.col = [226, 220, 206]; roof(&mut p, 146, 100, 104) }
        (St::Barn, 1) => { ext(&mut p, WoodPainted, 224, 178, 98); p.accent.col = [186, 132, 60]; p.door.col = [168, 68, 56]; roof(&mut p, 168, 92, 70) }
        (St::Barn, 2) => { ext(&mut p, WoodRough, 196, 190, 178); p.accent.col = [96, 122, 132]; p.door.col = [66, 96, 116]; roof(&mut p, 150, 164, 172) }
        (St::Barn, _) => { ext(&mut p, WoodPainted, 124, 152, 120); p.accent.col = [84, 112, 88]; p.door.col = [226, 176, 88]; roof(&mut p, 184, 194, 196) }
        (St::Modern, 1) => { ext(&mut p, Plaster, 224, 166, 134); p.accent.col = [150, 108, 78]; p.trim_in.col = [150, 108, 78]; p.wall_in.col = [255, 240, 224]; p.low_in.col = p.wall_in.col }
        (St::Modern, 2) => { ext(&mut p, Plaster, 104, 122, 152); p.trim.col = [240, 232, 212]; p.frame.col = p.trim.col; p.base.col = p.trim.col; p.accent.col = [214, 164, 104]; p.wall_in.col = [238, 242, 248]; p.low_in.col = p.wall_in.col }
        (St::Modern, _) => { ext(&mut p, Plaster, 194, 206, 184); p.accent.col = [240, 172, 66]; p.wall_in.col = [244, 248, 236]; p.low_in.col = p.wall_in.col }
        (St::Industrial, 1) => { ext(&mut p, Corrugated, 230, 182, 84); p.door.col = [61, 79, 115]; roof(&mut p, 190, 196, 196) }
        (St::Industrial, 2) => { ext(&mut p, Corrugated, 238, 230, 208); p.trim.col = [61, 79, 115]; p.frame.col = [61, 79, 115]; p.door.col = [238, 99, 69]; roof(&mut p, 104, 158, 158) }
        (St::Industrial, _) => { ext(&mut p, Corrugated, 134, 112, 132); p.trim.col = [232, 222, 198]; p.frame.col = [232, 222, 198]; p.door.col = [226, 172, 74]; roof(&mut p, 214, 206, 188) }
        (St::Cabin, 1) => { ext(&mut p, WoodRough, 158, 112, 76); p.trim.col = [206, 168, 118]; p.frame.col = [244, 235, 211]; p.accent.col = [226, 98, 70]; p.door.col = [214, 92, 66]; roof(&mut p, 112, 108, 122) }
        (St::Cabin, 2) => { ext(&mut p, WoodRough, 142, 158, 120); p.trim.col = [236, 224, 192]; p.accent.col = [236, 224, 192]; p.door.col = [222, 164, 62]; roof(&mut p, 146, 112, 88) }
        (St::Cabin, RIVER) => { ext(&mut p, WoodRough, 204, 196, 178); p.trim.col = [120, 100, 84]; p.frame.col = [122, 143, 172]; p.accent.col = [122, 143, 172]; p.door.col = [122, 143, 172]; roof(&mut p, 104, 124, 116) }
        (St::Cabin, _) => { ext(&mut p, WoodRough, 204, 196, 178); p.trim.col = [120, 100, 84]; p.frame.col = [52, 142, 142]; p.accent.col = [52, 142, 142]; p.door.col = [52, 142, 142]; roof(&mut p, 104, 124, 116) }
    }
    roles(p)
}
/// Role ids live in the upper six flag bits while a part is being built, so finishes can repaint a baked mesh. They are stripped before registration.
const EXT: u8 = 1;
const FAR: u8 = 2;
const ROLES: u8 = 13;
fn roles(mut p: Pal) -> Pal { for r in 1..=ROLES { if let Some(q) = role_mut(&mut p, r) { q.flag = q.flag & 3 | r << 2 } } p }
fn role_mut(p: &mut Pal, r: u8) -> Option<&mut Paint> { Some(match r { EXT => &mut p.ext, FAR => &mut p.far, 3 => &mut p.trim, 4 => &mut p.frame, 5 => &mut p.accent, 6 => &mut p.base, 7 => &mut p.wall_in, 8 => &mut p.low_in, 9 => &mut p.trim_in, 10 => &mut p.roof, 11 => &mut p.roof_far, 12 => &mut p.ridge, 13 => &mut p.door, _ => return None }) }
/// The same mesh in another finish, or None when nothing on it changes colour. AO, weathering and board-to-board variation are kept.
pub fn repaint(m: &pal_core::MeshData, st: St, finish: u8) -> Option<pal_core::MeshData> {
    let (mut a, mut b) = (pal(st), pal_finish(st, finish)); type Change = Option<([f32; 3], pal_core::material::Mat, pal_core::material::Mat)>;
    let t: Vec<Change> = (0..=ROLES).map(|r| { let (x, y) = (*role_mut(&mut a, r)?, *role_mut(&mut b, r)?); if x.col == y.col && x.mat == y.mat { return None } Some((std::array::from_fn(|k| y.col[k] as f32 / x.col[k].max(1) as f32), x.mat, y.mat)) }).collect();
    let mut o = m.clone(); let mut hit = false; for v in &mut o.verts { let Some(Some((k, from, to))) = t.get((v.flags >> 2) as usize) else { continue }; hit = true; for c in 0..3 { v.col[c] = (v.col[c] as f32 * k[c] + 0.5).min(255.0) as u8 } if v.mat == *from as u8 { v.mat = *to as u8 } } hit.then_some(o)
}
pub fn strip_roles(m: &mut pal_core::MeshData) { for v in &mut m.verts { v.flags &= 3 } }
