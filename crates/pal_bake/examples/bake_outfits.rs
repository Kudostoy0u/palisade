//! Bakes the wardrobe's outfits: `cargo run --release -p pal_bake --features character --example bake_outfits -- outfit_1 outfit_2 [--draft]`; no name = all.
//! A baker of its own, because `examples/bake.rs` is part of every pack's key: a new outfit here leaves all other packs valid.
//! A new outfit needs its recipe in `bake/`, a row in `recipe` and a row in `src/key.rs`. Pack and pictures go to shots/hero/.
//! This file only chooses, prints and draws. Whatever changes a pack belongs into the recipe or into `bake/outfits.rs`, which
//! are part of the keys; this file is not, so one more outfit leaves the packs of the others valid.
#[path = "../bake/crew.rs"]
mod crew;
#[path = "../bake/outfits.rs"]
mod outfits;

use pal_bake::noise::*;
use pal_bake::preview::*;
use pal_bake::*;
use pal_core::glam::*;
use pal_core::math::{lerp, saturate, smoothstep};
use pal_core::mesh::*;
use pal_core::{Image, Mat};
use std::path::Path;

const ALL: [&str; 3] = ["outfit_1", "outfit_2", "outfit_3"];

fn recipe(asset: &str) -> Option<(Hero<'static>, String)> {
    match asset {
        "outfit_1" => Some(crew::salvager(1)),
        "outfit_2" => Some(crew::salvager(2)),
        "outfit_3" => Some(crew::salvager(3)),
        _ => None,
    }
}

/// Whole figure from both sides and in shade, then head, back of the head and legs, then the textures.
fn pictures(baked: &Baked, asset: &str) -> Result<(), String> {
    let (sun, sun_behind) = (vec3(0.5, 0.62, -0.6), vec3(-0.5, 0.62, 0.6));
    let (front, back) = (vec3(0.45, 0.12, -1.0), vec3(-0.4, 0.15, 1.0));
    let (middle, head, legs) = (vec3(0.0, 0.95, 0.0), vec3(0.0, 1.62, 0.0), vec3(0.0, 0.45, 0.0));
    let shot = |from: Vec3, at: Vec3, dist: f32, fov: f32, sun: Vec3| {
        render(baked, &View { sun, ..View::new(at + from.normalize() * dist, at, fov, 720, 960) })
    };
    let save = |shots: &[Image], name: &str| {
        row(shots).save_png(format!("shots/hero/{asset}{name}.png")).map_err(|e| format!("{asset}{name}.png: {e}"))
    };
    save(&[shot(front, middle, 3.1, 40.0, sun), shot(back, middle, 3.1, 40.0, sun_behind), shot(front, middle, 3.1, 40.0, Vec3::ZERO)], "")?;
    save(&[shot(front, head, 0.75, 34.0, sun), shot(back, head, 0.85, 36.0, sun_behind), shot(front, legs, 1.2, 44.0, sun)], "_near")?;
    save(&[half(&baked.albedo[0]), half(&baked.normal), half(&baked.orm), half(&baked.layout)], "_maps")
}

fn bake(asset: &str, draft: bool) -> Result<(), String> {
    let (mut hero, name) = recipe(asset).ok_or_else(|| format!("no recipe for {asset}"))?;
    outfits::prepare(&mut hero);
    if draft {
        hero = hero.draft();
    }
    let baked = hero.bake();
    println!("{name}: {}", baked.stats);
    let jump = seam_jump(&baked);
    println!("    light jump at chart borders: median {:.1}, 95% {:.1}, worst {:.1} degrees", jump.0, jump.1, jump.2);
    pictures(&baked, asset)?;
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let file = format!("shots/hero/{}", key::file_name(asset, key::key(&crates, asset)));
    baked.pack(outfits::NEAR, vec![]).save(Path::new(&file)).map_err(|e| format!("{file}: {e}"))?;
    println!("wrote {file}");
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let draft = args.iter().any(|a| a == "--draft");
    let named: Vec<&str> = args.iter().map(String::as_str).filter(|a| !a.starts_with("--")).collect();
    std::fs::create_dir_all("shots/hero").map_err(|e| e.to_string())?;
    let wanted = if named.is_empty() { ALL.to_vec() } else { named };
    wanted.into_iter().try_for_each(|asset| bake(asset, draft))
}
