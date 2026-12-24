//! STAKEMAUL. Ballast: dark oak with a hazard-yellow band, maroon leather. Bogle: pale oak with an oxblood band, chart canvas and straw lace.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "drum" => painted(finish("timber_z", [0x8A5836, 0xA37E54]), |p| p.z, 0.1650, 0.1970, [0xDDA62F, 0x7C2B2B]).with(|s, o| {
            // end grain is darker, bruised and dirty in the splits
            let t = smoothstep(0.286, 0.297, s.p.z);
            let ring = fbm3(s.p * vec3(260.0, 260.0, 20.0), 3, 5) - 0.5;
            o.col = o.col.lerp(o.col * (0.74 + 0.5 * ring), t);
            over(o, 0.85 * smoothstep(0.35, 0.75, (1.0 - s.ao) * 1.4), 0x2C1B12, 0.90, 0.0);
        }),
        "hoops" | "hook" => finish("forged", [0x4B4E55, 0x4A4644]),
        "handle" => finish("timber", [0xC29A66, 0xB08A5E]),
        "collar" => finish("leather", [0x74303A, 0xBFA97E]),
        "lace" => finish("cord", [0xD8C39A, 0x7C2B2B]),
        _ => return None,
    })
}
