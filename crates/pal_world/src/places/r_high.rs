//! Region `high`: ZENITH, north of z -140: the frozen tarn, the cable car, storm houses cut into the snow, High Camp. Area (x; z): -950..-230; -950..-140. Plan: docs/REGIONS.md. This file belongs to the region's designer.
use crate::out::Info;
use crate::plan::*;
use pal_core::*;
use std::f32::consts::PI;

/// Everything this region puts on the island: the station as it stands until the Island director switches to `region_new`.
pub fn region(p: &mut Plan, seed: u64) { super::upland::zenith(p, seed) }
/// The rebuilt heights: the old station with the crew's beach, the tarn bowl with the ice harvest and the cable car.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) {
    p.snowline(vec2(-705.0, -460.0), vec2(-465.0, -240.0), 70.0, 48.0); p.snowline(vec2(-690.0, -650.0), vec2(-400.0, -430.0), 50.0, 64.0);
    super::upland::zenith(p, seed);
    beach(p, seed);
    bowl(p, seed);
    heights(p, seed);
    camp(p, seed);
    if BARRIERS_ON { barriers(p, seed) }
}
/// Top of the tarn's ice. The lake's water stands at 60.4.
const ICE: f32 = 60.75;
/// Rope heights at the dock wheel, the summit tower and the tower behind it, and where they stand. The spans `rope_w` and `rope_e` are modelled for exactly these numbers.
const DOCK: (Vec2, f32) = (vec2(-549.0, -358.0), 73.5);
const SUMMIT: (Vec2, f32) = (vec2(-458.0, -450.0), 162.6);
const BACK: (Vec2, f32) = (vec2(-422.0, -478.0), 140.8);
/// Yaw that turns -Z from `a` towards `b`.
fn towards(a: Vec2, b: Vec2) -> f32 { let d = b - a; (-d.x).atan2(-d.y) }

/// The crew's beach before the research station, under the windows of the lab.
fn beach(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "The Crew's Beach", -324.5, -523.0, 7., 6., false, seed);
    s.put("high/crew_beach", 0., 0., PI, Y::Up(0.02), 1.0, mesh::rgb(0xFFFFFF)); s.tint("market_stall", -2.4, -2.3, PI, mesh::rgb(0xEE6345)); s.put("picnic_table", -2.3, 1.0, 0.25, Y::Up(0.06), 1.0, mesh::rgb(0xFFFFFF)); s.put("boat_small", 2.7, -1.4, 1.15 + PI, Y::Up(0.05), 1.0, mesh::rgb(0xF4EBD3)); s.loot(LootKind::Floor, 0.3, -0.6, 0.);
}
/// The bowl of the tarn: ice harvest in front, dock on the far shore, both cabins on the crest, one storm house in the east slope.
fn bowl(p: &mut Plan, seed: u64) {
    p.claim("high", vec2(-640., -392.), vec2(-498., -262.), true);
    let mut s = Site::new(p, "The Ice Harvest", -590., -300., 62.3, 40., false, seed); let c = s.c;
    // `put` takes metres from the site's centre; everything here is easier to read in world metres
    let at = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: Y| { let m = format!("high/{m}"); s.put(&m, x - c.x, z - c.y, yaw, y, 1.0, mesh::rgb(0xFFFFFF)) };
    s.pad_y(-592. - c.x, -306.4 - c.y, 1.9, 2.7, 1.6, 61.3); at(&mut s, "tarn_ice", -584., -332., 0., Y::Abs(ICE)); at(&mut s, "haul_slide", -592., -309.6, 0., Y::Abs(ICE + 0.6)); at(&mut s, "ice_saw", -596.5, -331.5, -PI * 0.5, Y::Abs(ICE));
    // storage yard on the south shore: lanes of stacked ice, open towards the slide
    for (m, x, z, yaw) in [("ice_stack", -601.5f32, -299.5f32, 0.06f32), ("ice_wall", -603.5, -293.6, 0.1), ("ice_wall", -596.6, -292.8, -0.05), ("ice_stack", -583.0, -298.0, PI + 0.05), ("ice_wall", -580.2, -291.8, 0.02), ("ice_wall", -573.2, -297.6, PI * 0.5 + 0.1), ("ice_block", -588.6, -300.6, 0.4), ("ice_block", -588.4, -291.2, -0.2), ("ice_block", -607.8, -302.6, 0.9), ("ice_block", -577.0, -303.0, 0.25)] { at(&mut s, m, x, z, yaw, Y::Ground) }
    for (x, z, yaw) in [(-618.0f32, -300.0f32, 0.9f32), (-562.0, -296.5, -0.3), (-551.0, -322.0, PI * 0.5 + 0.2), (-622.0, -330.0, PI * 0.5)] { at(&mut s, "snow_berm", x, z, yaw, Y::Up(-0.05)) }
    // cable car
    let up = towards(DOCK.0, SUMMIT.0); let over = towards(SUMMIT.0, BACK.0); s.pad_y(DOCK.0.x - c.x, DOCK.0.y - c.y, 9.0, 8.5, 4.0, DOCK.1 - 11.1); at(&mut s, "cable_dock", DOCK.0.x, DOCK.0.y, up, Y::Abs(DOCK.1 - 11.1)); at(&mut s, "rope_w", DOCK.0.x, DOCK.0.y, up, Y::Abs(DOCK.1)); s.pad_y(SUMMIT.0.x - c.x, SUMMIT.0.y - c.y, 3.7, 3.7, 3.0, SUMMIT.1 - 15.6); s.pad_y(BACK.0.x - c.x, BACK.0.y - c.y, 3.7, 3.7, 3.0, BACK.1 - 15.6); at(&mut s, "cable_tower", SUMMIT.0.x, SUMMIT.0.y, (up + over) * 0.5, Y::Abs(SUMMIT.1 - 15.2)); at(&mut s, "rope_e", SUMMIT.0.x, SUMMIT.0.y, over, Y::Abs(SUMMIT.1)); at(&mut s, "cable_tower", BACK.0.x, BACK.0.y, over, Y::Abs(BACK.1 - 15.2));
    // the cabins pass each other at the top: one 10 m below the tower on the left rope, one 9 m behind it on the right
    let hang = |a: (Vec2, f32), b: (Vec2, f32), q: f32, side: f32, sag: f32| { let u = (b.0 - a.0).normalize_or(Vec2::X); let r = vec2(-u.y, u.x); (a.0.lerp(b.0, q) + r * 4.5 * side, a.1 + (b.1 - a.1) * q - sag * 4.0 * q * (1.0 - q)) };
    let (a, ya) = hang(DOCK, SUMMIT, 0.903, -1.0, 0.6); let (b, yb) = hang(SUMMIT, BACK, 0.2, 1.0, 0.6); at(&mut s, "cable_cabin_steep", a.x, a.y, up + PI, Y::Abs(ya)); at(&mut s, "cable_cabin", b.x, b.y, over, Y::Abs(yb));
    // storm house: a tight pad cut into the slope, door to the west, and a ledge at roof height behind it for the hatch
    // Where low and high ground meet they step up by a storey; that step stands inside the back wall, never open behind it
    s.pad_y(-521.71 - c.x, -325. - c.y, 7.72, 4.9, 6.5, 65.4); s.pad_y(-509.3 - c.x, -325. - c.y, 3.72, 4.4, 1.5, 69.5); at(&mut s, "storm_house", -524., -325., PI * 0.5, Y::Abs(65.4)); s.p.clear.push((vec2(-528., -325.), 7.0));
    // marked way: yard, storm house, dock
    for (x, z) in [(-566.0f32, -290.0f32), (-546.0, -300.0), (-541.0, -320.2), (-533.0, -334.0), (-540.0, -340.0), (-612.0, -290.0), (-626.0, -312.0), (-624.0, -345.0), (-606.0, -362.0), (-566.0, -361.0)] { at(&mut s, "marker_pole", x, z, PI * 0.8, Y::Ground) }
    for (m, x, z, yaw) in [("drift_a", -628.0f32, -297.0f32, 0.4f32), ("drift_a", -566.0, -286.5, 1.2), ("drift_a", -535.5, -338.0, 0.1), ("drift_a", -610.0, -288.5, 1.6), ("drift_a", -588.0, -286.5, 1.5), ("drift_a", -626.0, -350.0, 0.0), ("drift_a", -553.5, -331.0, 3.2)] { at(&mut s, m, x, z, yaw, Y::Tilt) }
    for (m, x, z, yaw) in [("ice_sled", -613.5f32, -293.0f32, 1.1f32), ("ice_sled", -548.8, -315.4, 0.12), ("ice_sled", -560.0, -294.4, -1.5)] { at(&mut s, m, x, z, yaw, Y::Tilt) }
    // trodden way slide -> shore -> dock stair, a branch up to the storm door, and the sledge road through the yard
    let mut way = |m: &str, pts: &[(f32, f32)]| for w in pts.windows(2) { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let d = b - a; let l = d.length(); let n = (l / 4.7).ceil().max(1.0) as i32; for i in 0..n { let q = a + d * ((i as f32 + 0.5) / n as f32); s.put(&format!("high/{m}"), q.x - c.x, q.y - c.y, (-d.y).atan2(d.x), Y::Span, 1.0, mesh::rgb(0xFFFFFF)) } };
    way("trail", &[(-586.0, -304.6), (-576.0, -306.6), (-562.0, -307.2), (-552.0, -306.6), (-547.4, -308.4)]); way("trail", &[(-545.4, -302.6), (-545.4, -310.0), (-544.0, -318.0), (-543.4, -327.0), (-544.6, -336.0), (-548.6, -343.6)]); way("trail", &[(-543.4, -322.6), (-537.4, -324.8), (-531.6, -325.0)]);
    way("sled_track", &[(-611.0, -296.4), (-600.0, -296.6), (-590.0, -295.2), (-577.0, -294.6), (-562.0, -294.6), (-551.0, -297.4), (-545.6, -303.6)]);
    // snow fences with their drifts: cover in the open middle and along the far shore
    for (x, z, yaw) in [(-556.0f32, -301.0f32, PI + 0.25f32), (-537.0, -315.6, -PI * 0.5 - 0.12), (-611.5, -366.5, PI + 0.12), (-557.0, -370.4, PI - 0.1), (-626.5, -322.0, PI * 0.5)] { at(&mut s, "snow_fence", x, z, yaw, Y::Span) }
    for (m, x, z, yaw) in [("ice_wall", -601.0f32, -364.6f32, 0.1f32), ("ice_block", -597.0, -362.6, 0.7), ("ice_wall", -578.5, -363.2, -0.2), ("snow_berm", -616.0, -362.0, 2.6)] { at(&mut s, m, x, z, yaw, Y::Ground) }
    at(&mut s, "sunk_sled", -590.0, -351.0, 2.7, Y::Abs(ICE)); s.p.loot.push(LootAt { p: vec2(-588.2, -354.8), kind: LootKind::Chest, yaw: 2.4, y: Some(ICE) });
    s.p.loot.push(LootAt { p: vec2(-516.0, -322.6), kind: LootKind::Chest, yaw: PI * 0.5, y: Some(65.45) }); s.p.loot.push(LootAt { p: vec2(-547.2, -356.0), kind: LootKind::Chest, yaw: up, y: Some(DOCK.1 - 6.55) }); s.loot(LootKind::Floor, -4.5, 4.5, 0.); s.loot(LootKind::AmmoBox, 14., 5., 0.4);
    // snow pines in three groups frame the bowl; trunk to trunk 3 to 5 m
    for (m, x, z, k) in [("pine_snow_a", -626.5f32, -339.0f32, 1.0f32), ("pine_snow_b", -630.5, -334.5, 0.86), ("pine_snow_young", -623.0, -336.0, 1.0), ("pine_snow_a", -533.0, -297.5, 1.05), ("pine_snow_b", -528.0, -301.5, 0.9), ("pine_snow_a", -527.0, -293.0, 0.92), ("pine_snow_young", -536.0, -303.0, 1.0), ("pine_snow_b", -563.0, -375.0, 1.0), ("pine_snow_a", -568.5, -377.5, 0.9), ("pine_snow_young", -559.5, -372.0, 1.1)] { s.put(&format!("nature/{m}"), x - c.x, z - c.y, x * 1.7, Y::Ground, k, mesh::rgb(0xFFFFFF)) }
    // three rock falls with clean snow between them: a ledge on top, a cluster or two, a few stones below. Yaws turn the face down the slope of the one fixed map
    for (m, x, z, yaw) in [("crag_a", -529.0f32, -425.0f32, 2.97f32), ("crag_b", -538.0, -413.0, 2.90), ("crag_b", -524.0, -411.0, 2.48), ("crag_b", -533.0, -403.0, 2.38),
        ("crag_a", -472.0, -376.0, 1.57), ("crag_b", -482.0, -365.0, 1.44), ("crag_b", -480.0, -385.0, 1.56), ("crag_b", -491.0, -372.0, 1.47),
        ("crag_a", -612.0, -404.0, 2.37), ("crag_b", -603.0, -393.0, 2.75), ("crag_b", -620.0, -394.0, -2.85), ("crag_b", -608.0, -384.0, 2.82)] { at(&mut s, m, x, z, yaw, Y::Up(-0.1)) }
    p.claim("high", vec2(-700., -490.), vec2(-562., -368.), false); p.claim("high", vec2(-425., -440.), vec2(-380., -290.), false); p.claim("high", vec2(-520., -345.), vec2(-400., -236.), false);
    p.claim("high", vec2(-562., -490.), vec2(-410., -368.), false); p.claim("high", vec2(-505., -368.), vec2(-425., -300.), false); p.claim("high", vec2(-660., -400.), vec2(-634., -284.), false);
    // nothing random on the yard, and a clean slope under the rope
    p.claim("high", vec2(-634., -368.), vec2(-528., -284.), false); p.claim("high", vec2(-634., -284.), vec2(-556., -262.), false); for i in 1..8 { let q = DOCK.0.lerp(SUMMIT.0, i as f32 / 7.0); p.claim("high", q - 17.0, q + 17.0, false) }
}
/// Trails over the whole ground: found as the cheapest walk over the fixed map. Lamp poles mark them all; `true` = above the snowline, where the way itself is trodden into the snow. (No `Plan::paths` here: those are graded like roads and would raise the slopes.)
const TRAILS: &[(bool, &[(f32, f32)])] = &[
    // storm house one, over the east shoulder to the summit, and down to the old station
    (true, &[(-503.0, -326.0), (-488.0, -311.0), (-476.0, -317.0), (-458.0, -317.0), (-440.0, -308.0), (-431.0, -300.0), (-422.0, -298.0), (-417.0, -311.0), (-420.0, -323.0), (-416.0, -332.0), (-428.0, -345.0), (-440.0, -356.0), (-437.0, -389.0), (-443.0, -413.0), (-446.0, -431.0), (-451.0, -438.0)]),
    (true, &[(-443.0, -413.0), (-431.0, -407.0), (-416.0, -404.0), (-404.0, -404.0), (-398.0, -428.0), (-389.0, -452.0), (-380.0, -479.0), (-379.0, -504.0)]),
    // storm house two, over the west rim to the lowland road
    (true, &[(-652.0, -348.0), (-659.0, -362.0), (-668.0, -371.0), (-689.0, -374.0), (-701.0, -380.0), (-713.0, -390.0), (-725.0, -376.0), (-746.0, -385.0)]),
    // north-west shore, the ridge, down to the camp in the north-west
    (true, &[(-624.0, -366.0), (-637.0, -376.0), (-633.0, -392.0), (-614.0, -419.0), (-605.0, -446.0), (-602.0, -458.0), (-614.0, -470.0), (-641.0, -466.0), (-656.0, -468.0), (-653.0, -476.0), (-629.0, -494.0), (-620.0, -502.0), (-632.0, -521.0), (-629.0, -536.0), (-641.0, -545.0), (-653.0, -557.0), (-656.0, -569.0), (-667.0, -587.0)]),
    (false, &[(-667.0, -587.0), (-688.0, -588.0), (-666.0, -611.0), (-674.0, -620.0), (-680.0, -644.0), (-698.0, -644.0), (-710.0, -627.0), (-721.0, -642.0), (-716.0, -665.0), (-713.0, -686.0), (-698.0, -712.0)]),
    // ridge to High Camp, High Camp to the summit, High Camp down to storm house three
    (true, &[(-614.0, -470.0), (-600.0, -463.0), (-594.0, -453.0), (-597.0, -438.0), (-583.0, -441.0), (-569.0, -445.0), (-568.0, -455.0), (-560.0, -463.0), (-553.0, -469.0)]),
    (true, &[(-553.0, -469.0), (-545.0, -466.0), (-518.0, -455.0), (-485.0, -449.0), (-467.0, -449.0)]),
    (true, &[(-553.0, -485.0), (-552.0, -496.0), (-552.0, -512.0), (-548.0, -527.0), (-541.0, -540.0), (-540.0, -556.0), (-532.0, -574.0), (-520.0, -585.0), (-510.0, -593.0)]),
    // storm house three to the mast, the valley and the back door of the old station
    (false, &[(-521.0, -608.0), (-512.0, -610.0), (-500.0, -605.0), (-482.0, -593.0), (-474.0, -602.0), (-467.0, -626.0), (-452.0, -605.0), (-450.0, -590.0), (-434.0, -590.0), (-425.0, -594.0), (-419.0, -609.0), (-404.0, -596.0), (-389.0, -589.0), (-368.0, -594.0), (-365.0, -581.0), (-383.0, -563.0), (-383.0, -541.0)]),
    (false, &[(-666.0, -611.0), (-656.0, -611.0), (-650.0, -626.0), (-644.0, -640.0), (-626.0, -647.0), (-617.0, -627.0), (-605.0, -629.0), (-590.0, -638.0), (-584.0, -653.0), (-566.0, -662.0), (-554.0, -671.0), (-542.0, -683.0), (-527.0, -683.0), (-530.0, -659.0), (-525.0, -640.0)]),
    // the north cape and the watch
    (false, &[(-500.0, -650.0), (-494.0, -662.0), (-488.0, -676.0), (-506.0, -692.0), (-533.0, -712.0), (-536.0, -737.0), (-533.0, -770.0)]),
    (false, &[(-536.0, -737.0), (-560.0, -752.0), (-584.0, -743.0), (-599.0, -716.0), (-617.0, -698.0), (-644.0, -689.0), (-671.0, -698.0), (-684.0, -716.0)]),
    (false, &[(-344.0, -560.0), (-350.0, -587.0), (-348.0, -605.0), (-341.0, -626.0), (-344.0, -645.0), (-362.0, -640.0), (-392.0, -638.0), (-404.0, -625.0), (-419.0, -638.0), (-416.0, -671.0), (-394.0, -695.0)]),
    // the south side: yard to the salvage heap, up to the shoulder, and west to cabin 12
    (false, &[(-590.0, -264.0), (-569.0, -248.0), (-551.0, -224.0), (-524.0, -235.0), (-503.0, -257.0), (-494.0, -272.0), (-488.0, -287.0), (-479.0, -314.0)]),
    (false, &[(-488.0, -287.0), (-470.0, -293.0), (-462.0, -270.0), (-455.0, -250.0), (-440.0, -243.0)]),
    (false, &[(-611.0, -264.0), (-635.0, -251.0), (-647.0, -239.0), (-671.0, -239.0), (-688.0, -233.0), (-686.0, -224.0)]),
    (false, &[(-404.0, -404.0), (-386.0, -390.0), (-362.0, -393.0), (-341.0, -398.0), (-323.0, -392.0), (-308.0, -389.0), (-305.0, -371.0)]),
    (false, &[(-694.0, -722.0), (-713.0, -707.0), (-728.0, -692.0), (-743.0, -665.0), (-764.0, -647.0), (-788.0, -641.0), (-818.0, -641.0), (-842.0, -650.0), (-854.0, -653.0), (-869.0, -683.0), (-887.0, -701.0), (-901.0, -703.0)]),
    (false, &[(-752.0, -389.0), (-776.0, -407.0), (-803.0, -419.0), (-833.0, -434.0), (-857.0, -425.0), (-898.0, -431.0)]),
    // the gaps between: pumphouse to the ridge, the long way round in the south, over to the salvage heap in the east, north cape point, a spur into the empty basin under the station
    (false, &[(-716.0, -500.0), (-710.0, -524.0), (-695.0, -515.0), (-683.0, -503.0), (-660.0, -493.0), (-667.0, -479.0), (-662.0, -468.0), (-656.0, -468.0)]),
    (false, &[(-551.0, -224.0), (-557.0, -212.0), (-572.0, -209.0), (-602.0, -194.0), (-620.0, -194.0), (-650.0, -179.0), (-668.0, -173.0), (-683.0, -176.0), (-707.0, -191.0), (-722.0, -209.0), (-737.0, -233.0)]),
    (false, &[(-440.0, -243.0), (-458.0, -218.0), (-455.0, -205.0), (-434.0, -212.0), (-410.0, -206.0), (-407.0, -226.0), (-389.0, -230.0), (-365.0, -227.0), (-335.0, -236.0), (-305.0, -245.0), (-296.0, -263.0)]),
    (false, &[(-540.0, -752.0), (-563.0, -770.0), (-584.0, -791.0), (-590.0, -800.0)]),
    (false, &[(-383.0, -542.0), (-398.0, -518.0), (-416.0, -512.0), (-440.0, -506.0)]),
    // spurs into the hollows and out to the points of the coast: each ends where there is something to see or to take cover behind
    (false, &[(-434.0, -590.0), (-440.0, -572.0), (-440.0, -560.0), (-449.0, -533.0)]),
    (false, &[(-545.0, -347.0), (-521.0, -368.0), (-506.0, -384.0), (-491.0, -398.0)]),
    (false, &[(-605.0, -629.0), (-617.0, -611.0), (-605.0, -608.0), (-588.0, -605.0), (-588.0, -592.0), (-581.0, -578.0)]),
    (false, &[(-748.0, -412.0), (-722.0, -420.0)]),
    (false, &[(-671.0, -239.0), (-680.0, -257.0), (-680.0, -287.0), (-687.0, -299.0), (-682.0, -320.0), (-671.0, -343.0)]),
    (false, &[(-506.0, -692.0), (-515.0, -704.0), (-494.0, -725.0), (-461.0, -731.0), (-464.0, -764.0), (-461.0, -785.0)]),
    (false, &[(-395.0, -725.0), (-371.0, -746.0), (-347.0, -767.0), (-338.0, -776.0)]),
    (false, &[(-776.0, -479.0), (-803.0, -500.0), (-812.0, -530.0), (-812.0, -539.0)]),
    (false, &[(-905.0, -413.0), (-911.0, -395.0), (-911.0, -371.0), (-881.0, -365.0), (-842.0, -353.0), (-812.0, -335.0)]),
    (false, &[(-368.0, -229.0), (-344.0, -248.0), (-354.0, -256.0), (-374.0, -269.0)]),
    (false, &[(-737.0, -233.0), (-749.0, -206.0), (-764.0, -176.0), (-776.0, -170.0), (-756.0, -150.0)]),
    (false, &[(-410.0, -206.0), (-400.0, -196.0), (-420.0, -173.0), (-422.0, -155.0), (-437.0, -144.0), (-461.0, -158.0), (-496.0, -170.0), (-500.0, -150.0)]),
    (false, &[(-400.0, -196.0), (-386.0, -185.0), (-392.0, -164.0), (-352.0, -161.0)]),
    (false, &[(-263.0, -701.0), (-278.0, -656.0), (-289.0, -627.0), (-272.0, -611.0)]),
    (false, &[(-788.0, -641.0), (-800.0, -668.0), (-803.0, -686.0)]),
    (false, &[(-539.0, -806.0), (-554.0, -835.0)]),
];
/// Rock falls away from the bowl, four pieces each: ledge on top, two clusters, a small one below; mesh, place, yaw with the face down the slope of the fixed map.
const FALLS: &[[(&str, f32, f32, f32); 4]] = &[
    [("crag_a", -590.0, -500.0, 2.02), ("crag_b", -598.0, -488.9, 1.32), ("crag_b", -605.2, -501.5, 1.50), ("crag_b", -610.2, -491.3, 1.02)],
    [("crag_a", -512.0, -520.0, -1.17), ("crag_b", -503.5, -530.7, -1.28), ("crag_b", -496.9, -517.7, -0.40), ("crag_b", -491.4, -527.7, -0.42)],
    [("crag_a", -660.0, -520.0, 2.51), ("crag_b", -661.9, -506.5, 2.39), ("crag_b", -674.2, -514.3, 2.44), ("crag_b", -673.9, -502.9, 2.57)],
    [("crag_a", -480.0, -520.0, 0.04), ("crag_b", -487.0, -531.7, -0.37), ("crag_b", -472.5, -533.3, 0.51), ("crag_b", -479.8, -542.0, 0.02)],
    [("crag_a", -455.0, -545.0, 1.54), ("crag_b", -467.2, -538.9, 0.79), ("crag_b", -467.7, -553.4, 1.22), ("crag_b", -477.0, -546.7, 0.88)],
    [("crag_a", -560.0, -425.0, 2.78), ("crag_b", -558.2, -411.5, 2.98), ("crag_b", -572.1, -415.7, 3.00), ("crag_b", -568.7, -404.8, -3.14)],
    [("crag_a", -405.0, -365.0, -2.35), ("crag_b", -391.9, -361.2, -1.64), ("crag_b", -401.3, -350.2, -1.47), ("crag_b", -390.0, -348.9, -1.46)],
    [("crag_a", -690.0, -540.0, 1.63), ("crag_b", -701.6, -532.8, 1.85), ("crag_b", -703.4, -547.3, 2.47), ("crag_b", -712.0, -539.8, 2.35)],
    [("crag_a", -430.0, -520.0, 0.20), ("crag_b", -438.7, -530.5, 0.80), ("crag_b", -424.7, -534.3, -0.18), ("crag_b", -433.3, -541.8, -0.17)],
];
/// Stops beside the trails, on small levelled places: kind, x, z, yaw with -Z towards the way, ground height. 0 bench and fire in the lee of a snow fence, 1 a sledge that lost its load, 2 a tent with its fire.
const STOPS: &[(u8, f32, f32, f32, f32)] = &[
    (0, -376.6, -459.9, 1.57, 87.8), (2, -736.9, -368.8, -0.79, 24.6), (2, -540.8, -734.5, -2.36, 28.2), (0, -517.8, -250.7, -2.36, 56.3), (2, -823.0, -639.8, 0.79, 25.4), (1, -766.2, -407.8, 1.57, 19.7), (1, -373.9, -560.1, 0.39, 91.9), (1, -719.9, -689.7, -1.57, 25.3), (1, -618.6, -700.3, 1.96, 20.4), (2, -586.5, -727.9, 1.96, 19.7), (1, -823.2, -415.4, -0.39, 23.6),
    (0, -422.0, -295.9, 1.18, 101.8), (1, -437.8, -362.6, -2.75, 131.1), (0, -623.7, -404.4, 2.75, 87.6), (2, -617.9, -543.1, 2.36, 98.8), (1, -685.1, -588.7, -0.79, 79.1), (1, -518.2, -454.5, -1.96, 134.6), (2, -561.0, -467.2, 2.75, 134.5), (2, -443.8, -603.3, 1.18, 34.6), (0, -344.1, -619.3, -3.14, 86.3), (1, -637.4, -245.5, 0.0, 44.4), (0, -711.5, -625.7, -0.39, 41.5),
];
/// Which pieces of the trodden way lie flat enough on the fixed map to be drawn, one letter per 4.9 m, one string per snow trail in `TRAILS`. Between them the poles lead on.
const TRODDEN: &[&str] = &[
    ".....x.............................x....x..x..x.x.xx.x....",
    "....................x.x.xx.xxxxxxx",
    "x...........................",
    "...........x...............................................................",
    "............x..x.......xx",
    "xx.....x..x.xx.....",
    "...............x.x............x",
];
/// Trails, the other two storm houses, High Camp with the squall table, the drift at the stopped cabin.
fn heights(p: &mut Plan, seed: u64) {
    let white = mesh::rgb(0xFFFFFF); let mut s = Site::new(p, "High Camp", -553., -477., 9., 9., true, seed); let c = s.c;
    let at = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: Y| { s.put(m, x - c.x, z - c.y, yaw, y, 1.0, white) }; let chest = |s: &mut Site, x: f32, z: f32, yaw: f32, y: Option<f32>| s.p.loot.push(LootAt { p: vec2(x, z), kind: LootKind::Chest, yaw, y });
    let mut drawn = TRODDEN.iter(); for (snow, pts) in TRAILS { let v: Vec<Vec2> = pts.iter().map(|q| vec2(q.0, q.1)).collect();
        if *snow { let mut flat = drawn.next().map(|s| s.bytes()); for w in v.windows(2) { let d = w[1] - w[0]; let n = (d.length() / 4.9).ceil().max(1.0) as i32; for i in 0..n { if flat.as_mut().is_some_and(|f| f.next() != Some(b'x')) { continue } let q = w[0] + d * ((i as f32 + 0.5) / n as f32); at(&mut s, "high/trail", q.x, q.y, (-d.y).atan2(d.x), Y::Tilt) } } }
        // a pole every 19 m (24 m low down), on the right going out; its board is read by whoever comes up
        let (gap, mut left) = (if *snow { 19.0 } else { 24.0 }, 5.0f32); for w in v.windows(2) { let d = w[1] - w[0]; let l = d.length(); let u = d.normalize_or(Vec2::X); let mut a = left; while a < l { let q = w[0] + u * a + vec2(-u.y, u.x) * 1.7; at(&mut s, "high/marker_pole", q.x, q.y, towards(w[1], w[0]), Y::Ground); a += gap } left = a - l } }
    // storm house two: door to the tarn, slit over it, hatch on the west rim
    s.pad_y(-638.29 - c.x, -350. - c.y, 7.72, 4.9, 6.5, 62.6); s.pad_y(-650.69 - c.x, -350. - c.y, 3.72, 4.4, 1.5, 66.7); at(&mut s, "high/storm_window", -636., -350., -PI * 0.5, Y::Abs(62.6)); s.p.clear.push((vec2(-632., -350.), 7.0)); chest(&mut s, -644.0, -352.6, -PI * 0.5, Some(62.65));
    // storm house three: door to the mast, the upper door snowed in, the way out dug to the east
    s.pad_y(-521.45 - c.x, -601.7 - c.y, 4.46, 7.72, 5.5, 82.4); s.pad_y(-511.1 - c.x, -593.7 - c.y, 4.92, 3.4, 1.8, 86.6); s.pad_y(-521. - c.x, -591.2 - c.y, 4.9, 1.82, 3.0, 86.3); at(&mut s, "high/storm_blind", -521., -604., 0., Y::Abs(82.4)); s.p.clear.push((vec2(-521., -608.), 6.0)); s.p.clear.push((vec2(-510., -594.), 6.0)); chest(&mut s, -523.6, -596.2, 0., Some(82.45));
    // High Camp: the hut on its knoll, one tent standing, stores under the lee of a fence
    s.pad_y(0., 0., 5.2, 6.6, 11.0, 134.6); at(&mut s, "high/squall_hut", -553., -477., 0., Y::Abs(135.4)); at(&mut s, "high/squall_needle", -553., -477., 0., Y::Abs(138.0)); chest(&mut s, -550.4, -480.0, PI, Some(135.45));
    // the stopped cabin behind the summit lies in a drift up to its sill
    for (x, z, h, blend, y) in [(-447.0f32, -451.0f32, 3.4f32, 9.0f32, 151.1f32), (-449.3, -443.4, 1.5, 4.0, 149.4), (-455.0, -442.6, 1.4, 4.0, 147.7)] { s.pad_y(x - c.x, z - c.y, h, h, blend, y) } chest(&mut s, -448.0, -453.4, 1.0, Some(151.35));
    for (kind, x, z, yaw, y) in STOPS { let (px, pz) = (x - c.x, z - c.y); s.pad_y(px, pz, 3.4, 3.4, 3.5, *y); let (sn, cs) = yaw.sin_cos(); let mut put = |m: &str, a: f32, b: f32, r: f32| s.put(m, px + a * cs + b * sn, pz - a * sn + b * cs, yaw + r, Y::Ground, 1.0, white);
        match kind { 0 => { put("high/snow_fence", 0.0, 2.6, 0.0); put("bench", -0.9, 1.3, 0.1); put("campfire", -0.6, -1.0, 0.0); put("log_pile", 2.3, 0.9, 0.2) } 1 => { put("high/ice_sled", -0.4, 0.2, 0.9); put("crate_wood", 1.9, 1.3, 0.4); put("crate_wood", 2.4, -0.7, 1.0); put("barrel", -2.3, 1.9, 0.0) } _ => { put("tent", 1.1, 1.3, 0.3); put("campfire", -1.3, -0.9, 0.0); put("log_pile", -2.2, 1.7, 1.3) } }
        let (a, b) = if *kind == 1 { (0.9, -2.0) } else { (0.9, -1.7) }; s.loot(if *kind == 1 { LootKind::AmmoBox } else { LootKind::Floor }, px + a * cs + b * sn, pz - a * sn + b * cs, *yaw) }
    // rock falls with snow pines at their feet; nothing random on the high snow between them
    let clear = |q: Vec2| TRAILS.iter().all(|(_, v)| v.windows(2).all(|w| { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let d = b - a; q.distance(a + d * ((q - a).dot(d) / d.length_squared().max(0.01)).clamp(0.0, 1.0)) > 4.5 }));
    for f in FALLS { for (i, (m, x, z, yaw)) in f.iter().enumerate() { s.put(&format!("high/{m}"), x - c.x, z - c.y, *yaw, Y::Up(-0.1), if i == 3 { 0.62 } else { 1.0 }, white) }
        let (x, z) = (f[3].1, f[3].2); for (m, dx, dz, k) in [("nature/pine_snow_a", 6.5f32, 3.0f32, 1.0f32), ("nature/pine_snow_b", 9.0, -1.5, 0.86), ("nature/pine_snow_young", 5.0, -5.0, 1.05)] { if clear(vec2(x + dx, z + dz)) { s.put(m, x + dx - c.x, z + dz - c.y, x * 1.7 + dx, Y::Ground, k, white) } } }
    for (x0, z0, x1, z1) in [(-706.0f32, -606.0f32, -562.0f32, -490.0f32), (-562.0, -612.0, -500.0, -490.0), (-500.0, -590.0, -410.0, -490.0)] { s.p.claim("high", vec2(x0, z0), vec2(x1, z1), false) }
    // the way up from Emberside: where the grass begins the fuel sledge stayed behind, its pole tells the crew where
    s.pad_y(-146.5 - c.x, -548. - c.y, 1.7, 2.3, 3.0, 29.0); at(&mut s, "high/fuel_sled", -146.5, -548., 0.5, Y::Ground); at(&mut s, "high/marker_pole", -149.8, -546.6, 0.4, Y::Ground); s.p.clear.push((vec2(-146.5, -548.), 4.0));
    // the pole without a house
    at(&mut s, "high/marker_pole", -566.0, -506.0, 0.6, Y::Ground); chest(&mut s, -564.4, -507.0, 0.6, None);
}
// ---------- the barriers beside the summit ----------
/// False takes the barriers, the slide and its search place out again.
pub const BARRIERS_ON: bool = true;
/// Rows of snow barriers along the contours of the fixed map: middle x, z and yaw with +Z uphill of every whole piece, then of every torn one. Printed from the fixed map.
const BARRIER_ROWS: &[(&[(f32, f32, f32)], &[(f32, f32, f32)])] = &[
    (&[(-424.9, -433.8, -1.94), (-427.2, -429.5, -2.18), (-429.7, -425.3, -2.05), (-432.3, -421.2, -2.23), (-435.4, -417.5, -2.31), (-435.2, -399.8, -0.97), (-432.8, -395.5, -1.17), (-431.0, -391.0, -1.19), (-429.0, -386.5, -1.13), (-428.5, -382.0, -1.80)], &[(-438.0, -413.5, -1.97), (-437.4, -404.1, -1.23)]),
    (&[(-412.5, -433.6, -1.76), (-413.6, -428.9, -1.86), (-415.1, -424.2, -1.91), (-416.9, -419.7, -2.00), (-418.5, -415.1, -1.78), (-414.4, -397.0, -0.85), (-411.3, -393.2, -0.97), (-409.1, -388.9, -1.20), (-407.2, -384.4, -1.13), (-405.8, -379.8, -1.45)], &[(-419.1, -410.2, -1.64), (-417.3, -400.9, -1.01)]),
    (&[(-400.3, -437.6, -1.69), (-401.7, -433.0, -2.07), (-403.6, -428.6, -1.90), (-404.4, -423.9, -1.56), (-405.1, -419.1, -1.86), (-405.5, -414.3, -1.47), (-392.3, -388.5, -1.13), (-390.9, -383.9, -1.42)], &[(-404.5, -409.6, -1.24)]),
    (&[(-527.9, -482.9, -0.49), (-524.1, -480.0, -0.81), (-520.7, -476.5, -0.79), (-516.8, -473.6, -0.48), (-512.5, -471.3, -0.49), (-498.6, -466.9, -0.21)], &[(-508.0, -469.3, -0.37), (-503.4, -467.9, -0.21)]),
    (&[(-472.3, -489.1, 0.36), (-476.5, -486.9, 0.60), (-480.6, -484.2, 0.57), (-484.4, -481.2, 0.75), (-488.6, -479.0, 0.22), (-503.0, -479.2, -0.17)], &[(-493.3, -478.8, -0.11), (-498.2, -478.9, 0.06)]),
    (&[(-588.1, -533.7, 0.72), (-583.9, -535.2, -0.04), (-579.0, -534.7, -0.16), (-574.2, -534.4, 0.01), (-569.3, -534.6, 0.07)], &[]),
    (&[(-577.6, -545.2, 0.09), (-572.8, -546.2, 0.32), (-568.6, -548.5, 0.66), (-565.0, -551.8, 0.86), (-561.2, -554.5, 0.38), (-556.6, -556.0, 0.23), (-551.8, -557.0, 0.20)], &[]),
    (&[(-674.5, -468.3, 2.28), (-672.7, -464.2, 1.72), (-670.6, -460.0, 2.35), (-667.0, -456.9, 2.52), (-663.2, -453.9, 2.42), (-659.2, -451.0, 2.62), (-655.1, -448.4, 2.52)], &[]),
    (&[(-471.7, -411.6, 2.40), (-474.4, -415.3, 1.99), (-477.2, -419.2, 2.42), (-480.9, -422.4, 2.44), (-485.0, -425.1, 2.66), (-489.5, -426.9, 2.83), (-494.2, -428.3, 2.90), (-498.9, -429.6, 2.83)], &[]),
];
/// Slopes that shed their snow, held by barriers. The packed snow behind a row is a way with a parapet. East of the summit a slide went through three rows where the path crosses them;
/// at its foot they dug out a sledge.
fn barriers(p: &mut Plan, seed: u64) {
    let white = mesh::rgb(0xFFFFFF); let mut s = Site::new(p, "Barriers", -418., -405., 100., 40., false, seed); let c = s.c;
    let at = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: Y| s.put(m, x - c.x, z - c.y, yaw, y, 1.0, white);
    for (whole, torn) in BARRIER_ROWS { for (m, v) in [("high/snow_barrier", whole), ("high/snow_barrier_torn", torn)] { for (x, z, yaw) in v.iter() { at(&mut s, m, *x, *z, *yaw, if m.ends_with("torn") { Y::Tilt } else { Y::Span }); s.p.clear.push((vec2(*x, *z), 4.0)) } } }
    for (x, z, yaw) in [(-392.5f32, -412.0f32, -1.45f32), (-383.0, -405.5, -1.3), (-381.0, -418.5, -1.7), (-496.0, -491.5, -0.1), (-487.5, -502.0, 0.35)] { at(&mut s, "high/slide_snow", x, z, yaw, Y::Tilt); s.p.clear.push((vec2(x, z), 5.0)) }
    // the slide took the snow further down than it lies otherwise
    s.p.snowline(vec2(-394.0, -420.0), vec2(-365.0, -403.0), 9.0, 56.0);
    // the search: probes above, the hole they dug on a levelled place, what came out of it
    let (x, z) = (-368.5f32, -411.0f32); s.pad_y(x - c.x, z - c.y, 3.4, 3.8, 3.5, 70.0); s.p.clear.push((vec2(x, z), 6.0)); at(&mut s, "high/probe_line", -374.6, -411.4, -1.45, Y::Span);
    at(&mut s, "high/snow_berm", x - 2.7, z, -1.45, Y::Ground); at(&mut s, "high/ice_sled", x + 0.3, z + 1.5, 0.5, Y::Tilt); at(&mut s, "crate_wood", x + 1.5, z - 0.4, 0.4, Y::Ground); at(&mut s, "high/marker_pole", x + 3.0, z + 3.0, 1.2, Y::Ground);
    s.p.loot.push(LootAt { p: vec2(x - 0.8, z - 2.0), kind: LootKind::Chest, yaw: -1.4, y: Some(70.05) }); s.p.loot.push(LootAt { p: vec2(-435.6, -424.6), kind: LootKind::Floor, yaw: 0.0, y: None });
    // snow pines in clumps where the slopes are open and no barrier stands
    for (x, z) in [(-642.0f32, -512.0f32), (-647.0, -531.0), (-683.0, -521.0), (-702.0, -501.0), (-636.0, -482.0), (-412.0, -494.0), (-404.0, -474.0), (-664.0, -436.0), (-532.0, -512.0), (-632.0, -440.0), (-664.0, -541.0)] { for (m, dx, dz, k) in [("nature/pine_snow_a", 0.0f32, 0.0f32, 1.0f32), ("nature/pine_snow_b", 3.4, -2.2, 0.85), ("nature/pine_snow_young", -2.6, -3.0, 1.0)] { s.put(m, x + dx - c.x, z + dz - c.y, x + dx * 1.7, Y::Ground, k, white) } }
}
/// Harvest, surface and solidity of this region's own meshes (`high/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    use Surface as F; let i = |harvest: Option<Harvest>, surface| Some(Info { harvest, surface, solid: true }); let h = |res, hp, yield_| Some(Harvest { res, hp, yield_ });
    match name { "storm_porch" => i(h(Resource::Wood, 900.0, 70), F::Wood), "snow_wall" | "snow_wall_start" => i(h(Resource::Brick, 320.0, 26), F::Snow), "snow_barrier" => i(h(Resource::Wood, 420.0, 34), F::Wood), "snow_barrier_torn" => i(h(Resource::Wood, 160.0, 14), F::Wood), "slide_snow" => i(None, F::Snow), "probe_line" => Some(Info { harvest: None, surface: F::Wood, solid: false }), "roof_ropes" | "snow_den" => i(None, F::Snow), "fuel_sled" => i(h(Resource::Metal, 360.0, 32), F::Metal), "ski_rack" => i(h(Resource::Wood, 150.0, 14), F::Wood), "watch_desk" => i(h(Resource::Wood, 340.0, 30), F::Wood), "watch_bunk" | "rescue_sled" => i(h(Resource::Wood, 260.0, 24), F::Wood), "flag_line" => i(h(Resource::Wood, 160.0, 12), F::Wood),
        "tarn_ice" | "drift_a" | "snow_berm" => i(None, F::Snow), "cable_cabin" | "cable_cabin_steep" | "cable_tower" => i(None, F::Metal), "rope_w" | "rope_e" | "squall_needle" => Some(Info { harvest: None, surface: F::Metal, solid: false }), "crag_a" | "crag_b" => i(None, F::Rock), "crew_beach" => i(None, F::Sand), "sunk_sled" => i(h(Resource::Wood, 260.0, 24), F::Wood), "trail" | "sled_track" => Some(Info { harvest: None, surface: F::Snow, solid: false }), "snow_fence" => i(h(Resource::Wood, 240.0, 22), F::Wood), "cable_dock" => i(None, F::Wood), "storm_house" | "storm_window" | "storm_blind" => i(h(Resource::Brick, 450.0, 55), F::Concrete), "squall_hut" => i(None, F::Wood),
        "tile_row" => i(h(Resource::Brick, 24.0, 3), F::Brick), "tile_row_down" | "tile_row_part" => i(h(Resource::Brick, 24.0, 2), F::Brick), "tile_stack" => i(h(Resource::Brick, 260.0, 26), F::Brick), "tile_kiln" => i(None, F::Brick), "tile_shed" => i(h(Resource::Wood, 1400.0, 110), F::Wood), "tile_cart" => i(h(Resource::Wood, 260.0, 24), F::Wood), "tile_bench" => i(h(Resource::Wood, 180.0, 16), F::Wood),
        "ice_block" => i(h(Resource::Brick, 160.0, 14), F::Rock), "ice_wall" => i(h(Resource::Brick, 420.0, 40), F::Rock), "ice_stack" => i(h(Resource::Brick, 700.0, 60), F::Rock), "ice_sled" => i(h(Resource::Wood, 260.0, 24), F::Wood), "ice_saw" => i(h(Resource::Metal, 500.0, 45), F::Metal), "marker_pole" => i(h(Resource::Metal, 90.0, 8), F::Metal), _ => None }
}
/// High Camp lived in: storm porches, guyed roofs, racks, snow walls and the fuel sledge at the station; the watch in the squall room; a shelter, a rescue sledge and torn flags along the way.
fn camp(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "High Camp", -365., -510., 20., 15., false, seed); let c = s.c; const Q: f32 = PI * 0.5;
    let at = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: Y| s.put(&format!("high/{m}"), x - c.x, z - c.y, yaw, y, 1.0, mesh::rgb(0xFFFFFF));
    // origin of a porch: the wall line at floor height; the house lies at +Z of it. The kit puts its doors there on the shipped island only
    if seed == 1 { for (x, z, yaw) in [(-375.13f32, -522.5f32, Q), (-362.5, -500.13, 0.0), (-342.5, -545.13, 0.0), (-284.87, -497.5, -Q)] { at(&mut s, "storm_porch", x, z, yaw, Y::Abs(92.0)) } }
    for (x, z, yaw) in [(-375.46f32, -527.2f32, Q), (-364.54, -528.3, -Q), (-367.3, -500.46, 0.0), (-360.3, -489.54, PI), (-338.2, -545.46, 0.0), (-284.54, -492.7, -Q)] { at(&mut s, "ski_rack", x, z, yaw, Y::Ground) }
    // roofs: ropes to the ground on the +Z side, hanging stones above the door side
    for (x, y, z, yaw) in [(-370.0f32, 100.0f32, -522.5f32, Q), (-370.0, 100.0, -537.5, Q), (-367.5, 96.0, -495.0, PI), (-357.5, 96.0, -495.0, PI), (-290.0, 96.0, -492.5, Q), (-290.0, 96.0, -507.5, Q)] { at(&mut s, "roof_ropes", x, z, yaw, Y::Abs(y)) }
    for (x, z, yaw) in [(-383.4f32, -522.6f32, Q), (-334.4, -482.3, PI), (-329.1, -482.0, PI), (-323.8, -482.6, PI + 0.22), (-556.8, -484.5, 0.0)] { at(&mut s, "snow_wall", x, z, yaw, Y::Ground) }
    at(&mut s, "snow_wall_start", -383.4, -518.3, Q, Y::Ground);
    at(&mut s, "fuel_sled", -351.6, -493.4, 0.12, Y::Ground);
    // the squall room
    at(&mut s, "watch_desk", -549.5, -476.6, Q, Y::Abs(135.4)); at(&mut s, "watch_bunk", -555.8, -473.58, 0.0, Y::Abs(135.4));
    // along the way
    at(&mut s, "snow_den", -364.0, -556.0, Q, Y::Ground); at(&mut s, "rescue_sled", -383.7, -488.0, 0.12, Y::Tilt);
    for (x, z, yaw) in [(-379.1f32, -506.6f32, 0.0f32), (-526.5, -462.4, -0.39)] { at(&mut s, "flag_line", x, z, yaw, Y::Span) }
}

/// Switch for the tile hill over Lanternmouth ([`tile_hill`]). It lies outside this region, on open ground nobody else claims.
pub const TILE_HILL_ON: bool = true;

/// One 5 m piece of a row: x, z, yaw. The numbers follow the contour lines of the shipped island, so a row bends with the slope and stays level.
type Row = &'static [(f32, f32, f32)];

/// Where people walk on the hill: every row and wall leaves a gap here. The first is the carters' way from the cape road past both sheds, the others go down to the village and up to the tea.
const TILE_WAYS: &[&[(f32, f32)]] = &[
    &[(694., -227.), (678., -236.), (660., -246.), (640., -254.), (620., -260.), (598., -263.), (574., -264.), (552., -262.), (532., -262.)],
    &[(574., -264.), (571., -250.), (566., -236.), (561., -222.), (556., -208.)], &[(612., -260.), (608., -246.), (606., -232.), (604., -214.)], &[(552., -262.), (548., -282.), (551., -302.), (556., -330.)],
];
const TILE_ROWS: &[Row] = &[
    &[(521.9, -217.4, 0.64), (525.2, -220.9, 0.98), (528.8, -224.1, 0.48), (533.4, -225.9, 0.24), (538.3, -226.8, 0.15), (543.3, -227.0, -0.08), (548.2, -226.6, -0.08), (553.2, -226.3, -0.05), (558.2, -226.6, 0.20), (562.9, -228.1, 0.39), (567.5, -230.0, 0.39), (572.1, -231.9, 0.42), (576.8, -233.7, 0.31), (581.6, -235.0, 0.24), (586.5, -236.0, 0.16), (591.4, -237.0, 0.22), (596.3, -237.3, -0.06), (601.0, -236.1, -0.46), (605.4, -233.6, -0.56), (609.6, -230.9, -0.60), (613.7, -228.1, -0.57), (618.1, -225.7, -0.45), (622.6, -223.6, -0.40)],
    &[(521.9, -226.4, 0.62), (525.2, -229.9, 1.01), (528.3, -233.8, 0.77), (532.4, -236.4, 0.37), (537.2, -237.0, -0.14), (541.8, -235.5, -0.48), (546.4, -233.6, -0.31), (551.3, -232.5, -0.12), (556.2, -232.4, 0.10), (561.1, -233.4, 0.27), (565.9, -234.9, 0.35), (570.5, -236.9, 0.46), (575.0, -238.8, 0.35), (579.7, -240.5, 0.35), (584.5, -242.1, 0.31), (589.3, -243.3, 0.17), (594.3, -243.4, -0.11), (599.1, -242.4, -0.31), (603.7, -240.5, -0.48), (608.1, -238.0, -0.56), (612.2, -235.3, -0.62), (616.2, -232.3, -0.66)],
    &[(521.7, -235.6, 0.74), (524.2, -239.6, 1.29), (526.7, -243.6, 0.71), (531.0, -245.5, 0.13), (535.8, -245.1, -0.29), (540.4, -243.2, -0.49), (545.0, -241.1, -0.39), (549.6, -239.3, -0.33), (554.5, -238.3, -0.07), (559.4, -238.7, 0.20), (564.2, -240.0, 0.35), (568.8, -241.9, 0.41), (573.4, -244.0, 0.44), (577.8, -246.2, 0.49), (582.4, -248.2, 0.32), (587.3, -249.2, 0.09), (592.2, -249.2, -0.09), (597.0, -248.1, -0.36), (601.7, -246.2, -0.39), (606.3, -244.2, -0.45), (610.6, -241.8, -0.56), (614.8, -239.0, -0.61)],
    &[(722.1, -195.8, -0.50), (725.8, -192.7, -0.90), (729.5, -189.5, -0.55), (733.8, -186.9, -0.52), (737.8, -184.0, -0.73), (741.5, -180.7, -0.71), (745.3, -177.5, -0.70), (749.4, -174.5, -0.57)],
    &[(724.4, -250.7, 0.27), (729.1, -250.8, -0.20), (732.2, -248.1, -1.22), (733.4, -243.3, -1.46), (733.8, -238.3, -1.51), (734.5, -233.4, -1.35), (736.2, -228.7, -1.07), (739.0, -224.7, -0.85), (742.6, -221.2, -0.70), (746.7, -218.4, -0.52), (751.2, -216.5, -0.27)],
    &[(468.3, -194.2, -2.32), (465.0, -190.4, -2.25), (461.8, -186.6, -2.32), (458.2, -183.1, -2.40), (454.4, -179.9, -2.49), (450.4, -176.9, -2.53), (446.3, -174.0, -2.50)],
    &[(641.8, -198.5, -0.70), (644.6, -194.7, -1.16), (647.7, -191.1, -0.53)],
    &[(692.5, -186.4, 0.15), (697.4, -187.1, 0.13), (702.4, -187.1, -0.11), (707.3, -186.2, -0.24), (712.1, -185.1, -0.22), (716.8, -183.4, -0.48), (721.1, -180.9, -0.59), (725.2, -178.0, -0.61)],
    &[(414.4, -189.3, -0.30), (418.8, -187.2, -0.55), (423.4, -185.3, -0.27), (428.2, -185.0, 0.14), (433.0, -186.1, 0.33), (437.7, -187.9, 0.39), (442.1, -190.2, 0.58), (446.2, -193.0, 0.63), (450.2, -196.0, 0.67), (454.1, -199.2, 0.70)],
];
const HILL_WALLS: &[Row] = &[
    &[(518.23, -207.97, 0.417), (522.25, -210.79, 0.804), (525.76, -214.35, 0.781), (529.56, -217.57, 0.626), (533.93, -219.90, 0.353), (538.75, -221.11, 0.139), (543.72, -221.60, 0.057), (548.72, -221.82, 0.029), (553.72, -221.97, 0.033), (558.67, -222.50, 0.178), (563.41, -223.97, 0.423), (568.04, -225.85, 0.349), (572.74, -227.57, 0.355), (577.46, -229.20, 0.311), (582.30, -230.42, 0.180), (587.24, -231.16, 0.119), (592.21, -231.75, 0.116), (597.18, -231.78, -0.103), (601.93, -230.46, -0.440), (606.32, -228.08, -0.554), (610.70, -225.69, -0.446), (615.20, -223.51, -0.455), (619.74, -221.43, -0.404), (624.47, -219.86, -0.237)],
    &[(548.51, -246.99, -0.333), (553.37, -246.01, -0.064), (558.31, -246.39, 0.216), (562.86, -248.27, 0.567), (566.96, -251.11, 0.646), (571.13, -253.85, 0.516), (575.66, -255.93, 0.344), (580.49, -257.10, 0.132), (585.44, -257.06, -0.150), (590.35, -256.12, -0.228), (595.14, -254.72, -0.342), (599.81, -252.93, -0.389), (604.35, -250.85, -0.470), (608.80, -248.55, -0.484), (613.23, -246.24, -0.480)],
    &[(485.57, -316.30, -0.832), (489.75, -314.59, 0.057), (494.56, -315.69, 0.391), (498.95, -318.03, 0.592), (502.67, -321.31, 0.854), (505.39, -325.45, 1.124), (506.69, -330.20, 1.483), (506.21, -335.09, 1.855)],
    &[(714.41, -169.37, -0.250), (719.04, -167.57, -0.492), (723.30, -164.98, -0.601), (727.16, -161.83, -0.770), (730.56, -158.17, -0.875)],
    &[(642.50, -262.13, 0.062), (646.47, -264.31, 0.940), (647.04, -268.65, 1.943), (645.33, -273.35, 1.898), (644.31, -278.21, 1.656)],
    &[(646.94, -295.90, 1.180), (647.81, -300.71, 1.604), (646.66, -305.47, 2.013)],
    &[(500.38, -220.14, -2.297), (496.81, -216.65, -2.440), (492.80, -213.70, -2.574), (488.47, -211.20, -2.662), (484.06, -208.85, -2.644), (479.87, -206.15, -2.492), (476.13, -202.85, -2.347)],
    &[(412.22, -167.01, -0.436), (416.43, -164.39, -0.678), (420.70, -161.90, -0.377), (425.52, -160.77, -0.083), (430.47, -161.01, 0.181), (435.23, -162.43, 0.398), (439.63, -164.77, 0.578), (443.61, -167.77, 0.715)],
];
const TEA_ROWS: &[Row] = &[
    &[(450.5, -320.2, -2.25), (446.6, -318.2, -3.07), (441.8, -318.8, 2.83), (436.9, -320.0, 2.94), (432.1, -319.9, -2.90), (429.0, -317.1, -1.89), (429.4, -312.7, -1.09), (431.9, -308.4, -0.99), (435.2, -304.7, -0.71), (439.2, -301.7, -0.56), (443.3, -298.9, -0.64), (447.3, -295.9, -0.68), (450.9, -292.4, -0.83)],
    &[(456.6, -320.1, -2.21), (452.9, -317.2, -2.72), (448.4, -315.0, -2.64), (443.8, -313.4, -3.01), (438.9, -313.0, -3.12), (435.5, -310.9, -1.99), (436.4, -307.2, -0.75), (440.4, -304.5, -0.45), (444.3, -301.5, -0.83), (447.8, -298.0, -0.75), (451.4, -294.5, -0.81), (454.5, -290.6, -0.98), (456.5, -286.1, -1.28)],
    &[(537.9, -301.4, 0.62), (541.1, -304.9, 1.05), (544.3, -308.6, 0.67), (548.6, -311.2, 0.40), (553.3, -312.6, 0.19), (558.2, -313.0, -0.04), (563.2, -312.5, -0.18), (568.1, -311.7, -0.14), (572.6, -312.6, 0.55), (574.2, -316.2, 1.71)],
    &[(538.0, -304.6, 0.61), (541.3, -308.0, 0.99), (544.7, -311.6, 0.62), (549.0, -314.0, 0.40), (553.6, -316.0, 0.42), (558.2, -317.8, 0.32), (562.7, -319.7, 0.48), (564.8, -323.2, 1.62)],
    &[(538.0, -307.7, 0.57), (541.5, -311.0, 0.94), (545.0, -314.5, 0.62), (549.2, -317.1, 0.51), (553.4, -319.9, 0.66), (556.8, -323.4, 0.93), (557.9, -327.8, 1.74)],
    &[(601.8, -298.5, -0.70), (603.7, -294.5, -1.52), (603.5, -289.5, -1.72), (602.4, -284.7, -1.86)],
];

/// The hill over Lanternmouth, where its sea-green roofs come from: tiles set out to dry in long rows that follow the slope, dry-stone terraces of 1.25 m, two beehive kilns to walk through, open drying sheds, clipped tea above.
/// Working ground without a name on the map, 20 m clear of the houses.
/// `tea`: Lanternmouth is switched on, so its mesh `lantern/tea_row` exists and the rows above the sheds are planted; without it the hill stands on its own.
pub fn tile_hill(p: &mut Plan, seed: u64, tea: bool) {
    if seed != 1 { return } // the rows are drawn for the shipped island
    const Q: f32 = PI * 0.5; const W: [u8; 3] = [255; 3];
    let mut s = Site::new(p, "Tile hill", 575., -250., 26., 60., false, seed); let c = s.c;
    let way = |x: f32, z: f32| { let q = vec2(x, z); TILE_WAYS.iter().flat_map(|w| w.windows(2)).map(|w| { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let d = b - a; q.distance(a + d * ((q - a).dot(d) / d.length_squared()).clamp(0.0, 1.0)) }).fold(f32::MAX, f32::min) };
    let at = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: Y| s.put(m, x - c.x, z - c.y, yaw, y, 1.0, W);
    // level ground for what has a floor: x, z, half x, half z, height
    for (x, z, hx, hz, y) in [(590.0f32, -274.0f32, 5.2f32, 5.2f32, 27.2f32), (556., -276., 5.2, 5.2, 26.7), (612., -272., 7.2, 4.0, 28.0), (534., -272., 7.2, 4.0, 28.0), (757., -232., 7.2, 4.0, 23.4)] { s.pad_y(x - c.x, z - c.y, hx, hz, 5.0, y); s.p.clear.push((vec2(x, z), hx + 3.0)); s.p.paves.push(Pave { lo: vec2(x - hx, z - hz), hi: vec2(x + hx, z + hz), cover: Cover::Dirt }) }
    at(&mut s, "high/tile_kiln", 590., -274., 0.35, Y::Abs(27.2)); at(&mut s, "high/tile_kiln", 556., -276., -0.3, Y::Abs(26.7));
    for (x, z, y) in [(612.0f32, -272.0f32, 28.0f32), (534., -272., 28.0), (757., -232., 23.4)] { at(&mut s, "high/tile_shed", x, z, 0.0, Y::Abs(y)) }
    // rows and walls along the slope. In a row every ninth piece or so is missing or has already fallen
    for (m, gap, rows) in [("high/tile_row", 3.6f32, TILE_ROWS), ("clutter/wall_stone", 4.4, HILL_WALLS), ("lantern/tea_row", 4.0, if tea { TEA_ROWS } else { &[] })] { let tile = m == "high/tile_row"; for (r, row) in rows.iter().enumerate() { for (i, (x, z, yaw)) in row.iter().enumerate() {
        if way(*x, *z) < gap { continue } let k = i * 5 + r * 7; if tile && k % 9 == 4 { continue }
        at(&mut s, match k % 9 { 7 if tile => "high/tile_row_down", 2 if tile => "high/tile_row_part", _ => m }, *x, *z, *yaw, Y::Span);
        // whoever clears it left the barrow there
        if tile && k % 9 == 2 && (r + i) % 3 == 0 && way(*x, *z) > 6.0 { let (sn, cs) = yaw.sin_cos(); at(&mut s, "wheelbarrow", x + 1.3 * cs + 1.75 * sn, z - 1.3 * sn + 1.75 * cs, yaw + 1.9, Y::Ground) }
        s.p.clear.push((vec2(*x, *z), if tile { 4.0 } else { 3.0 }));
    } } }
    // bundled for the carter: beside the sheds, along the cape road, in the rows
    for (x, z, yaw) in [(604.0f32, -265.4f32, 0.1f32), (620.5, -265.8, -0.2), (541., -265.2, 0.0), (575., -271., Q), (690., -178., 0.75), (706., -179., 0.5), (704., -174., -0.3), (676., -178., 0.7), (651., -196., 0.6), (640., -222., 0.4), (748., -225.6, 0.0), (766., -225.8, 0.3), (500., -209., -0.8), (476., -186., 0.3), (500., -300., 0.2), (742., -206., 0.8), (662., -166., 0.4), (685., -160., -0.2), (490., -285., 0.3), (505., -262., -0.5), (672., -285., 0.1), (790., -240., 0.6)] { at(&mut s, "high/tile_stack", x, z, yaw, Y::Tilt) }
    at(&mut s, "high/tile_cart", 664., -203., -0.7, Y::Tilt); at(&mut s, "high/tile_cart", 436., -173., 0.4, Y::Tilt);
    // the bare back of the hill: a cart on its way to the mast has set down part of its load
    at(&mut s, "high/tile_cart", 431., -261.5, 1.1, Y::Tilt); at(&mut s, "high/tile_stack", 434.2, -265.6, 0.5, Y::Tilt); at(&mut s, "high/tile_stack", 450., -239., -0.2, Y::Tilt);
    for (x, z, yaw) in [(601.0f32, -280.0f32, 0.2f32), (545.2, -270., Q), (767.5, -233., Q)] { at(&mut s, "high/tile_bench", x, z, yaw, Y::Ground) }
    for (m, x, z, yaw) in [("wheelbarrow", 581.0f32, -266.8f32, 2.1f32), ("wheelbarrow", 522., -240., 0.6), ("log_pile", 581., -281., 0.3), ("log_pile", 547.6, -283., -0.2), ("hand_cart", 632., -250., 1.3), ("hand_cart", 749., -238.6, 0.4), ("hand_cart", 645., -164., 0.9), ("hand_cart", 688., -262., 2.2), ("log_pile", 789., -208., 0.2), ("log_pile", 673., -151., 1.2), ("log_pile", 520., -286., 0.5), ("wheelbarrow_loaded", 470., -260., 1.0), ("wheelbarrow", 782., -170., 2.6), ("barrel", 598.2, -270., 0.0), ("barrel", 526., -267., 0.0), ("bench", 512., -231., 2.4)] { at(&mut s, m, x, z, yaw, Y::Ground) }
    for (kind, x, z, yaw, y) in [(LootKind::Floor, 590.0f32, -274.0f32, 0.0f32, 27.2f32), (LootKind::Floor, 556., -276., 0.0, 26.7), (LootKind::Chest, 612., -272., 0.0, 28.0), (LootKind::Floor, 534., -272., 0.0, 28.0), (LootKind::AmmoBox, 757., -232., 0.0, 23.4)] { s.p.loot.push(LootAt { p: vec2(x, z), kind, yaw, y: Some(y) }) }
    for w in TILE_WAYS { let pts = w.iter().map(|q| vec2(q.0, q.1)).collect(); s.p.paths.push(Road { pts, half: 1.3, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "carters' way".into() }) }
}
