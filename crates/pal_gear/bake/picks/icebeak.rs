//! ICEBEAK. Cornice: ink and signal orange on dark steel. Spindrift: white enamel and light steel, orange only in the webbing.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "block" => struck(finish("forged", [0x4E545D, 0x6A7279]), 0.284, 0.300, 0xB9BDBC, 0.70),
        "band" => finish("enamel", [0xDE6A2C, 0xEDE7DA]),
        "beak" => finish("steel", [0x8D979D, 0xA8B1B5]).with(|s, o| {
            let t = smoothstep(0.255, 0.300, -s.p.z);
            o.col = o.col.lerp(hex(0xC4CACB), 0.6 * t);
        }),
        "socket" => finish(if p.kind == "cast" { "cast" } else { p.kind }, [0x36404F, 0xB9BBB6]),
        "grip" => finish("rubber", [0x2A303C, 0x39424F]),
        "webbing" => finish("webbing", [0xD0652F, 0xE07A35]),
        _ => return None,
    })
}
