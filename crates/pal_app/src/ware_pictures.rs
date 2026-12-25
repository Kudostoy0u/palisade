//! Pictures of everything that can be worn, for the Locker and the Item Shop: the painter of `UiTex::Wares`.
//!
//! Places and ids: `pal_core::ware_atlas`. The path tracer and its studio are those of the item pictures
//! (`item_icons`); here it sees the baked surfaces, so a picture has the colours of the thing in the game.
//!
//! Drawing takes processor minutes and happens only in `--bake`; the game reads the finished file.
//! Look at it: `cargo test --release -p pal_app ware_pictures -- --ignored --nocapture` writes
//! `shots/pal_icons/wares.png`.
use crate::baked_skin::{tangents, Skins, BARE};
use crate::item_icons::{develop, fold, library, shoot_painted, Pose, POSE, SPP};
use pal_core::hero::HeroSet;
use pal_core::ware_atlas::{self as atlas, Cell, WARES};
use pal_core::skeleton::{J, JOINTS};
use pal_core::{material::MATS, AnimInput, Hold, Image, Mat, MeshData, MeshRegistry, Quat, Vec2, Vec3};
use pal_gear::wear::gauge;
use pal_profile::UnlockKind;
use rayon::prelude::*;
use std::path::Path;

/// Longest side of a thing in its tile: "solid margins on all ends" (docs/POLISH.md, slot row).
const THING: f32 = 0.72;
const STOCK_GLIDER: &str = "gear/glider";
/// Fabric and trim of the glider as issued (sRGB); `ending::glider` gives the game the same.
const ISSUED: [u32; 2] = [0xF2E6CC, 0xEE6345];

/// How one ware is drawn.
#[derive(Clone, Copy, Debug)]
struct Recipe {
    mesh: &'static str,
    /// The Water gauge has its column of water.
    water: bool,
    /// Colourway of the baked surface.
    way: u32,
    /// Colours of the two paintable areas (sRGB).
    tints: [u32; 2],
    pose: Pose,
    /// People: what the arms do.
    arms: Arms,
    /// People: which part of them the tile shows.
    frame: Frame,
    /// Metres added all round to cords and wires, which would vanish at the size of a tile.
    bolder: f32,
}

/// The part of a person that fills the tile.
#[derive(Clone, Copy, Debug)]
struct Frame {
    /// The middle of the back instead of the face.
    behind: bool,
    /// Metres from edge to edge of the tile, at the depth of that point.
    tile: f32,
    /// Height of that point in the tile, from the top.
    line: f32,
}

/// From the knee up, the face in the upper quarter.
const KNEE_UP: Frame = Frame { behind: false, tile: 1.42, line: 0.21 };
/// From behind and from the belt up, for what the outfit carries on its back.
const BELT_UP: Frame = Frame { behind: true, tile: 0.92, line: 0.66 };

/// How somebody stands for his picture. Quiet and everyday, the same for everybody whatever he wears.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Arms {
    Hang,
    FistOnHip,
    Behind,
    Folded,
}

fn glider(tints: [u32; 2]) -> Recipe {
    // from behind and high above, across the tile: the canvas is what one buys
    let pose = Pose { yaw: 0.0, tip: 72.0, roll: 34.0, fill: THING, dist: 3.2, exposure: 0.80, ..POSE };
    Recipe { mesh: STOCK_GLIDER, water: false, way: 0, tints, pose, arms: Arms::Hang, frame: KNEE_UP, bolder: 0.0 }
}

/// Canvas from the shop, a rank or a story. `None` for one that this build's profile does not know yet.
fn canvas(id: &str) -> Option<Recipe> {
    let paint = pal_profile::stock::finish(id).filter(|finish| finish.kind == UnlockKind::Glider)?;
    let bytes = |c: [u8; 3]| u32::from_be_bytes([0, c[0], c[1], c[2]]);
    Some(glider([bytes(paint.main), bytes(paint.accent)]))
}

/// A glider with a shape of its own.
fn craft(mesh: &'static str) -> Option<Recipe> {
    let stock = glider([0xFFFFFF; 2]);
    // seen from above, so that the painted side shows; the bell and the two wheels are read from the side
    let upright = matches!(mesh, "gear/glider_bellcanopy" | "gear/glider_vanewheel");
    let (yaw, tip, roll) = if upright { (26.0, 34.0, 8.0) } else { (18.0, 50.0, 26.0) };
    let pose = Pose { yaw, tip, roll, ..stock.pose };
    Some(Recipe { mesh, pose, ..stock })
}

/// The pickaxes after Kedge: mesh and colourway, in the order of the wardrobe's PICKAXES.
fn tool(id: &str) -> Option<(&'static str, u32)> {
    const FIRST: usize = 3;
    const SHAPES: [&str; 8] = [
        "gear/pickaxe_striker",
        "gear/pickaxe_mattock",
        "gear/pickaxe_adze",
        "gear/pickaxe_icebeak",
        "gear/pickaxe_conductor",
        "gear/pickaxe_gaff",
        "gear/pickaxe_stakemaul",
        "gear/pickaxe_sieve",
    ];
    let place = id.strip_prefix("pickaxe.")?.parse::<usize>().ok()?.checked_sub(FIRST)?;
    Some((SHAPES.get(place / 2)?, (place % 2) as u32))
}

fn recipe(id: &str) -> Option<Recipe> {
    // the front of a model is -Z: 25 degrees away from looking straight at the viewer; `Model::portrait` does the framing
    let figure = Pose { yaw: 205.0, tip: 4.0, dist: 4.0, exposure: 1.12, ..POSE };
    let plain = |mesh, pose| Some(Recipe { mesh, water: false, way: 0, tints: [0xFFFFFF; 2], pose, arms: Arms::Hang, frame: KNEE_UP, bolder: 0.0 });
    let person = |mesh, arms| plain(mesh, figure).map(|r| Recipe { arms, ..r });
    // worn on the back: what one sees is the side away from the body (+Z)
    let back = Pose { yaw: 28.0, tip: 14.0, fill: THING, dist: 4.2, exposure: 1.10, ..POSE };
    let pick = Pose { yaw: 74.0, tip: 6.0, roll: -40.0, fill: THING, dist: 4.0, exposure: 1.20, ..POSE };
    let kedge = |way| Recipe { mesh: "gear/pickaxe_kedge", water: false, way, tints: [0xFFFFFF; 2], pose: pick, arms: Arms::Hang, frame: KNEE_UP, bolder: 0.0 };
    if let Some(outfit) = id.strip_prefix("back.") {
        let worn = recipe(outfit).filter(|r| !r.frame.behind && r.mesh.starts_with("outfit/"));
        if let Some(worn) = worn {
            let pose = Pose { yaw: 28.0, tip: 6.0, ..worn.pose };
            return Some(Recipe { pose, arms: Arms::Hang, frame: BELT_UP, ..worn });
        }
    }
    if let Some((mesh, way)) = tool(id) {
        // bare grey steel, also shown on the grey of the commonest rarity. No `gloss`: it turns every dent of the hammered steel into a white speck
        let pose = if id == "pickaxe.6" { Pose { exposure: 1.46, ..pick } } else { pick };
        return Some(Recipe { mesh, pose, ..kedge(way) });
    }
    match id {
        "outfit.0" => person("outfit/0", Arms::FistOnHip),
        "outfit.1" => person("outfit/1", Arms::Folded),
        "outfit.2" => person("outfit/2", Arms::Behind),
        // fair skin and a white cape: less light, or both turn to chalk
        "outfit.3" => person("outfit/3", Arms::FistOnHip).map(|r| Recipe { pose: Pose { exposure: 0.70, ..r.pose }, ..r }),
        "outfit.4" => person("outfit/4", Arms::Folded),
        "outfit.5" => person("outfit/5", Arms::Folded),
        "outfit.6" => person("outfit/6", Arms::FistOnHip),
        "outfit.7" => person("outfit/7", Arms::Folded),
        "outfit.8" => person("outfit/8", Arms::Hang),
        "outfit.9" => person("outfit/9", Arms::Folded),
        "outfit.10" => person("outfit/10", Arms::FistOnHip),
        "outfit.11" => person("outfit/11", Arms::Hang),
        "outfit.12" => person("outfit/12", Arms::Behind),
        "back.0" => plain("gear/backpack_a", back),
        "back.1" => plain("gear/backpack_b", back),
        "back.2" => plain("gear/backpack_c", back),
        "back.3" => plain("gear/backpack_gauge", back).map(|r| Recipe { water: true, ..r }),
        "back.4" => plain("gear/back_birdbox", back),
        "back.5" => plain("gear/back_lantern", back),
        "back.6" => plain("gear/back_platecam", back),
        "back.7" => plain("gear/back_boxkite", back).map(|r| Recipe { bolder: 0.0028, ..r }),
        "pickaxe.0" => plain("gear/pickaxe", pick),
        "pickaxe.1" => Some(kedge(0)),
        "pickaxe.1.crane" => Some(Recipe { mesh: "gear/pickaxe_kedge_crane", ..kedge(1) }),
        "glider.0" => Some(glider(ISSUED)),
        "glider.1" => craft("gear/glider_keelwing"),
        "glider.2" => craft("gear/glider_tatter"),
        "glider.3" => craft("gear/glider_eaves"),
        "glider.4" => craft("gear/glider_bellcanopy"),
        "glider.5" => craft("gear/glider_vanewheel"),
        "glider.6" => craft("gear/glider_glasshouse"),
        "glider.7" => craft("gear/glider_oddment"),
        "glider.8" => craft("gear/glider_snowkite"),
        "glider.9" => craft("gear/glider_pleat"),
        id => canvas(id),
    }
}

/// A mesh as it stands before the camera, with the tangents of its baked surface.
struct Model {
    mesh: MeshData,
    tangents: Vec<Vec3>,
    /// People: where the face and the middle of the back are.
    face: Option<Vec3>,
    back: Option<Vec3>,
}

impl Model {
    fn new(mesh: &MeshData, tints: [u32; 2], arms: Arms) -> Model {
        let mut model = Model { mesh: mesh.clone(), tangents: tangents(mesh), face: None, back: None };
        if !mesh.skin.is_empty() {
            model.stand(arms);
        }
        for v in &mut model.mesh.verts {
            for (_, tint) in tints.iter().enumerate().filter(|(slot, _)| v.flags >> slot & 1 == 1) {
                let [_, r, g, b] = tint.to_be_bytes();
                for (c, t) in v.col.iter_mut().zip([r, g, b]) {
                    *c = multiply(*c, t);
                }
            }
        }
        model
    }

    fn stand(&mut self, arms: Arms) {
        let animator = at_ease(arms);
        let at = |joint: J, from: Vec3| {
            let bone = animator.palette.get(joint as usize)?;
            Some(bone.transform_point3(JOINTS[joint as usize].2 + from))
        };
        self.face = at(J::Head, FACE);
        self.back = at(J::Chest, BACK);
        let skin = std::mem::take(&mut self.mesh.skin);
        for ((v, bones), tangent) in self.mesh.verts.iter_mut().zip(&skin).zip(&mut self.tangents) {
            let (mut p, mut n, mut t) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
            for (joint, weight) in bones.joints.iter().zip(bones.weights).filter(|(_, w)| *w > 0) {
                let Some(bone) = animator.palette.get(*joint as usize) else { continue };
                let weight = f32::from(weight) / 255.0;
                p += bone.transform_point3(v.p()) * weight;
                n += bone.transform_vector3(v.n()) * weight;
                t += bone.transform_vector3(*tangent) * weight;
            }
            v.pos = p.into();
            v.set_n(n);
            *tangent = t;
        }
    }
}

impl Model {
    /// A person in his frame: all at the same scale, cut by the lower edge only.
    /// The camera is that of `shoot_painted`, which fits the whole outline into `fill` and moves it by `shift`.
    fn portrait(&self, pose: Pose, frame: Frame) -> Pose {
        let Some(focus) = (if frame.behind { self.back } else { self.face }) else { return pose };
        let turn = Quat::from_rotation_x(pose.tip.to_radians()) * Quat::from_rotation_y(pose.yaw.to_radians());
        let (a, b) = self.mesh.bounds();
        let seen = |p: Vec3| turn * (p - (a + b) * 0.5);
        let radius = self.mesh.verts.iter().map(|v| seen(v.p()).length()).fold(0.01, f32::max);
        let away = radius * pose.dist;
        let flat = |q: Vec3| q.truncate() / (away - q.z);
        let outline = self.mesh.verts.iter().map(|v| flat(seen(v.p())));
        let (low, high) = outline.fold((Vec2::MAX, Vec2::MIN), |(l, h), q| (l.min(q), h.max(q)));
        let (focus_at, middle) = (seen(focus), (low + high) * 0.5);
        let scale = (away - focus_at.z) / frame.tile;
        let offset = (flat(focus_at) - middle) * scale;
        // sideways half way between that point and the outline: a rod or a crane must not push him aside
        let shift = Vec2::new(-offset.x * 0.5, frame.line - 0.5 + offset.y);
        Pose { fill: (high - low).max_element() * scale, shift, face: Some(focus), ..pose }
    }
}

/// The middle of the face from the head joint.
const FACE: Vec3 = Vec3::new(0.0, 0.10, -0.08);
/// The middle of the back, where a pack would sit, from the chest joint.
const BACK: Vec3 = Vec3::new(0.0, 0.05, 0.20);

/// The lobby's calm standing pose, two seconds in.
fn at_ease(arms: Arms) -> pal_character::Animator {
    use pal_character::anim::MenuCarry;
    let carry = match arms {
        Arms::Hang => None,
        Arms::FistOnHip => Some((MenuCarry::FistOnHip, 0.6)),
        Arms::Behind => Some((MenuCarry::Behind, -0.6)),
        Arms::Folded => Some((MenuCarry::Folded, -0.8)),
    };
    let mut animator = pal_character::Animator::new();
    animator.set_item(None);
    if let Some((carry, stance)) = carry {
        animator.menu_carry(carry);
        animator.menu_stance(stance);
        animator.set_menu(true);
    }
    settle(animator)
}

fn settle(mut animator: pal_character::Animator) -> pal_character::Animator {
    let input = AnimInput { grounded: true, hold: Hold::Empty, ..Default::default() };
    for _ in 0..120 {
        animator.update(&input, 1.0 / 60.0, 0, &|_, _| 0.0);
    }
    animator
}

/// Two sRGB bytes multiplied as light, like `Instance::tint` in the renderer.
fn multiply(a: u8, b: u8) -> u8 {
    use crate::item_icons::{byte_lin, to_srgb};
    (to_srgb(byte_lin(a) * byte_lin(b)) * 255.0 + 0.5) as u8
}

struct Job {
    cell: Cell,
    key: u64,
    model: Model,
    /// Index into the unpacked surfaces.
    skin: Option<usize>,
    pose: Pose,
}

fn unpack(reg: &MeshRegistry, sets: &[HeroSet], wanted: &[(&str, Recipe)]) -> Skins {
    let there = wanted.iter().filter(|(_, r)| reg.get(r.mesh).is_some());
    Skins::unpack(sets, there.map(|(_, r)| (r.mesh, r.way)))
}

fn source() -> u64 {
    let parts = [
        include_str!("ware_pictures.rs"),
        include_str!("baked_skin.rs"),
        include_str!("item_icons.rs"),
        env!("PAL_KEY_TEXTURES"),
    ];
    parts.iter().fold(0xcbf2_9ce4_8422_2325, |h, part| fold(h, part.as_bytes()))
}

/// Makes the thin parts of a mesh thicker by `by` metres all round. A part is what hangs together; volume over surface tells a cord from a board.
fn bolder(mesh: &mut MeshData, by: f32) {
    const THIN: f32 = 0.004;
    if by <= 0.0 {
        return;
    }
    // corners at the same place are one point, whatever their normals say
    let mut places = std::collections::HashMap::new();
    let point: Vec<usize> = mesh
        .verts
        .iter()
        .map(|v| {
            let next = places.len();
            *places.entry(v.p().to_array().map(|x| (x * 1.0e5).round() as i32)).or_insert(next)
        })
        .collect();
    let mut parent: Vec<usize> = (0..places.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let corners = |t: &[u32]| [t[0] as usize, t[1] as usize, t[2] as usize];
    for t in mesh.idx.chunks_exact(3) {
        let [a, b, c] = corners(t).map(|i| root(&mut parent, point[i]));
        parent[b] = a;
        let c = root(&mut parent, c);
        parent[c] = root(&mut parent, a);
    }
    let part: Vec<usize> = (0..parent.len()).map(|i| root(&mut parent, i)).collect();
    let (mut volume, mut surface) = (vec![0.0f32; part.len()], vec![0.0f32; part.len()]);
    let mut outward = vec![Vec3::ZERO; part.len()];
    for t in mesh.idx.chunks_exact(3) {
        let at = corners(t);
        let [a, b, c] = at.map(|i| mesh.verts[i].p());
        let across = (b - a).cross(c - a);
        let own = part[point[at[0]]];
        volume[own] += a.dot(b.cross(c)) / 6.0;
        surface[own] += across.length() * 0.5;
        for i in at {
            outward[point[i]] += across;
        }
    }
    for (v, &at) in mesh.verts.iter_mut().zip(&point) {
        // a round cord of radius r: volume over surface = r / 2
        let own = part[at];
        if volume[own].abs() * 2.0 < THIN * surface[own] {
            v.pos = (v.p() + outward[at].normalize_or_zero() * by).to_array();
        }
    }
}

fn jobs(reg: &MeshRegistry, sets: &[HeroSet], skins: &Skins, wanted: &[(&str, Recipe)]) -> Vec<Job> {
    let base = source();
    let part = |name: &str| reg.get(name).map(|id| &reg.asset(id).lods[0]).filter(|m| !m.idx.is_empty());
    let job = |(id, recipe): &(&str, Recipe)| {
        let mut mesh = part(recipe.mesh)?.clone();
        bolder(&mut mesh, recipe.bolder);
        if let Some(column) = part("gear/backpack_gauge_liquid").filter(|_| recipe.water) {
            let level = gauge::liquid(gauge::NEUTRAL, Vec2::ZERO);
            let mut column = column.clone().transform(level);
            column.verts.iter_mut().for_each(|v| v.uv = BARE); // not in the atlas of the frame
            mesh.append(&column);
        }
        let skin = skins.find(sets, recipe.mesh, recipe.way);
        if skin.is_none() && pal_gear::picks::find(recipe.mesh).is_some() {
            return None; // until its pack is loaded this name shows a copy of the stock pickaxe
        }
        let model = Model::new(&mesh, recipe.tints, recipe.arms);
        let pose = model.portrait(recipe.pose, recipe.frame);
        let mut key = fold(fold(base, bytemuck::cast_slice(&model.mesh.verts)), bytemuck::cast_slice(&model.mesh.idx));
        key = fold(key, format!("{pose:?}").as_bytes());
        key = fold(key, &skins.key(skin).to_le_bytes());
        Some(Job { cell: atlas::place(id)?, key, model, skin, pose })
    };
    wanted.par_iter().filter_map(job).collect()
}

fn draw(jobs: &[&Job], skins: &Skins) -> Vec<Image> {
    let mut used = vec![false; MATS.len()];
    for job in jobs {
        for v in job.model.mesh.verts.iter().filter(|v| job.skin.is_none() || v.uv == BARE) {
            used[Mat::from_u8(v.mat) as usize] = true;
        }
    }
    let materials = library(&used);
    let one = |job: &&Job| {
        let skin = job.skin.map(|i| (skins.get(i), job.model.tangents.as_slice()));
        let size = (atlas::CELL, atlas::CELL);
        let mut film = shoot_painted(&job.model.mesh, skin, &job.pose, &materials, size, SPP);
        film.plain = true; // blacks stay neutral: a canvas is chosen by its colour
        develop(&film, job.pose.stands)
    };
    jobs.par_iter().map(one).collect()
}

/// Everything there is to draw. An outfit that nobody can choose yet is Datum once more in the registry.
fn all() -> Vec<(&'static str, Recipe)> {
    let number = |id: &str| id.trim_start_matches("back.").strip_prefix("outfit.").and_then(|n| n.parse().ok()).unwrap_or(0);
    let finished = WARES.iter().filter(|id| number(id) < pal_character::OUTFITS_READY);
    finished.filter_map(|id| Some((*id, recipe(id)?))).collect()
}

/// Draw what is new and write the file. Only for `--bake`, after the baked surfaces are in `reg`.
pub fn bake(reg: &MeshRegistry, sets: &[HeroSet], file: &Path) -> Result<Image, String> {
    let wanted = all();
    let skins = unpack(reg, sets, &wanted);
    let jobs = jobs(reg, sets, &skins, &wanted);
    let (mut sheet, old) = read(file).unwrap_or_else(|| (Image::new(atlas::WIDTH, atlas::HEIGHT), vec![]));
    let stale: Vec<&Job> = jobs.iter().filter(|j| !old.contains(&(j.key, j.cell))).collect();
    // a ware that is gone leaves no picture behind
    for (_, cell) in old.iter().filter(|(_, c)| !jobs.iter().any(|j| j.cell == *c)) {
        sheet.blit(&Image::new(atlas::CELL, atlas::CELL), cell[0], cell[1]);
    }
    if stale.is_empty() && old.len() == jobs.len() {
        return Ok(sheet);
    }
    for (job, picture) in stale.iter().zip(draw(&stale, &skins)) {
        sheet.blit(&picture, job.cell[0], job.cell[1]);
    }
    write(file, &sheet, &jobs).map_err(|e| format!("ware pictures: {}: {e}", file.display()))?;
    crate::info!("assets", "ware pictures: {} of {} drawn", stale.len(), jobs.len());
    Ok(sheet)
}

/// The finished sheet, and the word to the pages which places are filled. `None`: they draw their symbols.
pub fn load(file: &Path) -> Option<Image> {
    let sheet = read(file).map(|(sheet, _)| sheet);
    atlas::set_shown(sheet.as_ref().map_or(0, |s| atlas::drawn(&s.px)));
    sheet
}

const MAGIC: u32 = 0x3152_4157;
/// Magic, number of pictures; then key, x and y of each; then the pixels.
const HEAD: usize = 8;
const ENTRY: usize = 16;

fn write(file: &Path, sheet: &Image, jobs: &[Job]) -> std::io::Result<()> {
    let mut out = Vec::with_capacity(HEAD + jobs.len() * ENTRY + sheet.px.len() * 4);
    out.extend(MAGIC.to_le_bytes());
    out.extend((jobs.len() as u32).to_le_bytes());
    for job in jobs {
        out.extend(job.key.to_le_bytes());
        out.extend(job.cell[0].to_le_bytes());
        out.extend(job.cell[1].to_le_bytes());
    }
    out.extend_from_slice(bytemuck::cast_slice(&sheet.px));
    let part = file.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&part, out)?;
    std::fs::rename(&part, file)
}

fn read(file: &Path) -> Option<(Image, Vec<(u64, Cell)>)> {
    let bytes = std::fs::read(file).ok()?;
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if word(0)? != MAGIC {
        return None;
    }
    let count = word(4)? as usize;
    let entry = |i: usize| {
        let at = HEAD + i * ENTRY;
        let key = u64::from(word(at)?) | u64::from(word(at + 4)?) << 32;
        Some((key, [word(at + 8)?, word(at + 12)?, atlas::CELL, atlas::CELL]))
    };
    let keys = (0..count.min(WARES.len())).map(entry).collect::<Option<Vec<_>>>()?;
    let pixels = bytes.get(HEAD + count.checked_mul(ENTRY)?..)?;
    // a file from before the sheet grew has fewer rows: its pictures stay where they are
    let row = (atlas::WIDTH * atlas::CELL) as usize;
    let rows = pixels.len() / (row * 4);
    let whole = pixels.len() == rows * row * 4 && rows <= atlas::ROWS as usize;
    if !whole || keys.iter().any(|(_, cell)| cell[1] as usize >= rows * atlas::CELL as usize) {
        return None;
    }
    let mut px = Vec::with_capacity(row * atlas::ROWS as usize);
    px.extend(pixels.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]));
    px.resize(row * atlas::ROWS as usize, [0; 4]);
    Some((Image { w: atlas::WIDTH, h: atlas::HEIGHT, px }, keys))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ware_has_a_recipe() {
        // a canvas that only a later profile knows has its place already
        let canvas = |id: &str| id.contains("glider.") && !id.ends_with(|c: char| c.is_ascii_digit());
        for id in WARES.iter().filter(|id| !id.is_empty()) {
            assert!(recipe(id).is_some() || canvas(id), "{id}: add a line to `recipe`");
        }
        let canvases = pal_profile::UNLOCKS.iter().filter(|u| u.kind == UnlockKind::Glider);
        for canvas in canvases {
            assert!(atlas::place(canvas.id).is_some(), "{}: add a line to `WARES`", canvas.id);
        }
    }

    #[test]
    fn the_file_comes_back_and_damage_is_noticed() {
        let file = std::env::temp_dir().join(format!("pal_wares_{}.bin", std::process::id()));
        let mut sheet = Image::new(atlas::WIDTH, atlas::HEIGHT);
        sheet.px[77] = [1, 2, 3, 255];
        let cell = atlas::place("outfit.1").unwrap();
        let model = Model { mesh: MeshData::new(), tangents: vec![], face: None, back: None };
        let job = Job { cell, key: 0x1234_5678_9ABC_DEF0, model, skin: None, pose: POSE };
        write(&file, &sheet, &[job]).unwrap();
        let (back, keys) = read(&file).unwrap();
        assert_eq!((back.px[77], keys), ([1, 2, 3, 255], vec![(0x1234_5678_9ABC_DEF0, cell)]));
        let bytes = std::fs::read(&file).unwrap();
        for cut in [0, 5, 20, bytes.len() / 2, bytes.len() - 1] {
            std::fs::write(&file, &bytes[..cut]).unwrap();
            assert!(read(&file).is_none(), "cut at {cut}");
        }
        // from before the last row was added
        let row = (atlas::WIDTH * atlas::CELL * 4) as usize;
        std::fs::write(&file, &bytes[..bytes.len() - row]).unwrap();
        let (old, keys) = read(&file).unwrap();
        assert_eq!((old.h, old.px.len(), old.px[77], keys.len()), (atlas::HEIGHT, sheet.px.len(), [1, 2, 3, 255], 1));
        assert!(old.px[sheet.px.len() - row / 4..].iter().all(|p| *p == [0; 4]));
        std::fs::remove_file(&file).unwrap();
    }

    /// The packs as the build box has them: `PAL_HERO_DIR`, else `shots/hero` of this tree.
    fn world() -> (MeshRegistry, Vec<HeroSet>) {
        let mut reg = MeshRegistry::new();
        pal_gear::register(&mut reg);
        pal_character::register(&mut reg);
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shots/hero");
        let dir = std::env::var_os("PAL_HERO_DIR").map_or(here, Into::into);
        let mut sets = vec![];
        for (asset, key) in env!("PAL_HERO").split(',').filter_map(|p| p.split_once(':')) {
            let pack = pal_core::hero::HeroPack::load(&dir.join(format!("hero_{asset}_{key}.bin")));
            let Some(pack) = pack else {
                println!("no pack for {asset}");
                continue;
            };
            for mesh in pack.reg.meshes {
                reg.replace(mesh);
            }
            sets.extend(pack.sets);
        }
        (reg, sets)
    }

    #[test]
    #[ignore = "draws for a minute, needs the baked packs"]
    fn sheet() {
        let (reg, sets) = world();
        let file = std::env::temp_dir().join(format!("pal_wares_sheet_{}.bin", std::process::id()));
        let image = bake(&reg, &sets, &file).unwrap();
        std::fs::remove_file(&file).unwrap();
        let shots = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shots/pal_icons");
        std::fs::create_dir_all(&shots).unwrap();
        image.save_png(&shots.join("wares.png")).unwrap();
        let shown = atlas::drawn(&image.px);
        for (id, r) in all() {
            let place = WARES.iter().position(|ware| *ware == id).unwrap();
            assert!(shown >> place & 1 == 1 || reg.get(r.mesh).is_none(), "{id}: nothing drawn");
        }
    }
}
