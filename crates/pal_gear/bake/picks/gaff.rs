//! GAFF. Sedge: tarred rope, dusk-blue line, brass. Gannet: slate rope, white line, gold.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "tines" => finish("steel_edge", [0x7C8488, 0x8B959B]).with(|s, o| {
            // mud and rust cling to the roots, the last centimetres are scoured by sand
            let t = smoothstep(0.235, 0.165, s.p.z + 0.03 * (fbm3(s.p * 45.0, 3, 5) - 0.5));
            over(o, 0.75 * t, 0x4A3A30, 0.80, 0.1);
        }),
        "fork" | "hook" => finish("forged", [0x4A5056, 0x5A646E]),
        "rope" => finish("tarred", [0x4A3A2F, 0x4C5868]),
        "lashing" => finish("cord", [0x54718F, 0xE8E1D0]),
        "brass" => finish("brass", [0xB48A45, 0xCFA044]),
        _ => return None,
    })
}
