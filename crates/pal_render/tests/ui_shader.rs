//! The renderer carries a copy of pal_ui's reference fragment shader (a dependency would be circular through pal_app's content graph).
//! Compared as text, so this needs neither pal_ui to compile nor a GPU.
#[test]
fn ui_fragment_shader_matches_pal_ui() {
    let between = |s: &'static str, a: &str, b: &str| -> &'static str { let i = s.find(a).unwrap_or_else(|| panic!("marker {a:?} not found")) + a.len(); &s[i..i + s[i..].find(b).unwrap_or_else(|| panic!("marker {b:?} not found"))] };
    let theirs = between(include_str!("../../pal_ui/src/lib.rs"), "FRAGMENT_MSL: &str = r#\"", "\"#;"); let ours = between(include_str!("../src/shaders/post.metal"), "// BEGIN pal_ui::FRAGMENT_MSL", "// END pal_ui::FRAGMENT_MSL");
    assert!(theirs.contains("fragment float4 ui_fs")); assert_eq!(theirs, ours, "copy pal_ui::FRAGMENT_MSL into crates/pal_render/src/shaders/post.metal");
}
