//! The stamp in every picture the game takes of itself: which source the program was built from, when, and what the picture shows. tools/sheet.sh refuses a
//! picture whose stamp is missing or older than the live tree (contract in tools/stamp.py). The hashes come from build.rs.
use std::{path::Path, time::{SystemTime, UNIX_EPOCH}};
use pal_core::Image;

pub const KEY: &str = "palisade-stamp";

/// `scenario` is the name of the picture; anything but letters, digits and `_ - . :` is left out, so the text stays valid JSON and ASCII.
pub fn text(scenario: &str, seed: Option<u64>) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs()); let name: String = scenario.chars().filter(|c| c.is_ascii_alphanumeric() || "_-.:".contains(*c)).collect();
    format!("{{\"v\":1,\"built\":{},\"captured\":{now},\"scenario\":\"{name}\",\"seed\":{},\"crates\":{{{}}}}}", env!("PAL_BUILT"), seed.map_or("null".into(), |s| s.to_string()), env!("PAL_STAMP"))
}

/// Saves a capture with its stamp. The error names the file.
pub fn save(img: &Image, path: &Path, scenario: &str, seed: Option<u64>) -> Result<(), String> { img.save_png_with(path, Some((KEY, &text(scenario, seed)))).map_err(|e| format!("cannot write {}: {e}", path.display())) }

#[cfg(test)]
mod tests {
    /// Writes one small picture; tools/stamp.py must accept it as made from the tree it was built from.
    #[test]
    fn a_capture_carries_the_hash_of_every_crate_that_is_seen() {
        let t = super::text("a \"b\"_1", Some(7)); assert!(t.contains("\"scenario\":\"ab_1\"") && t.contains("\"seed\":7"), "{t}"); assert_eq!(t.matches("pal_").count(), 13, "{t}");
        super::save(&pal_core::Image::new(4, 4), std::path::Path::new("../../shots/pal_app/stamp_test.png"), "stamp_test", None).unwrap();
    }
}
