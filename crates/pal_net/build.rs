//! One number for everything two computers must agree on in a match: the sources of the simulation and of the protocol. Whoever has another number is told so
//! before he gets in, instead of seeing a match that drifts apart.
use std::path::{Path, PathBuf};

const PARTS: [&str; 9] = ["pal_core", "pal_move", "pal_build", "pal_sim", "pal_net", "pal_living", "pal_sandbox", "pal_vehicle", "pal_world"];

fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    let mut all: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect();
    all.sort();
    for p in all {
        if p.is_dir() {
            sources(&p, out)
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p)
        }
    }
}

fn main() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut hash = 0xcbf29ce484222325u64;
    let mut add = |bytes: &[u8]| {
        for b in bytes {
            hash = (hash ^ *b as u64).wrapping_mul(0x100000001b3)
        }
    };
    println!("cargo:rerun-if-changed=build.rs");
    for part in PARTS {
        let folder = crates.join(part).join("src");
        println!("cargo:rerun-if-changed={}", folder.display());
        let mut files = vec![];
        sources(&folder, &mut files);
        for f in files {
            // the name counts, too, but not where the project lies on this computer
            add(f.strip_prefix(&crates).unwrap_or(&f).to_string_lossy().as_bytes());
            add(&std::fs::read(&f).unwrap_or_default());
        }
    }
    println!("cargo:rustc-env=PAL_BUILD={hash:016x}");
}
