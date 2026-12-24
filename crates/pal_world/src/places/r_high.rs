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
    s.pad_y(-521.2 - c.x, -325. - c.y, 8.2, 4.9, 6.5, 65.4); s.pad_y(-509. - c.x, -324. - c.y, 3.4, 5.4, 1.5, 69.5); at(&mut s, "storm_house", -524., -325., PI * 0.5, Y::Abs(65.4)); s.p.clear.push((vec2(-528., -325.), 7.0));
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
    s.pad_y(-638.8 - c.x, -350. - c.y, 8.2, 4.9, 6.5, 62.6); s.pad_y(-651. - c.x, -350.5 - c.y, 3.4, 5.4, 1.5, 66.7); at(&mut s, "high/storm_window", -636., -350., -PI * 0.5, Y::Abs(62.6)); s.p.clear.push((vec2(-632., -350.), 7.0)); chest(&mut s, -644.0, -352.6, -PI * 0.5, Some(62.65));
    // storm house three: door to the mast, the upper door snowed in, the way out dug to the east
    s.pad_y(-521. - c.x, -601.2 - c.y, 4.9, 8.2, 5.5, 82.4); s.pad_y(-510.6 - c.x, -593.7 - c.y, 4.4, 3.4, 1.8, 86.6); at(&mut s, "high/storm_blind", -521., -604., 0., Y::Abs(82.4)); s.p.clear.push((vec2(-521., -608.), 6.0)); s.p.clear.push((vec2(-510., -594.), 6.0)); chest(&mut s, -523.6, -596.2, 0., Some(82.45));
    // High Camp: the hut on its knoll, one tent standing, stores under the lee of a fence
    s.pad_y(0., 0., 5.2, 6.6, 11.0, 134.6); at(&mut s, "high/squall_hut", -553., -477., 0., Y::Abs(135.4)); chest(&mut s, -550.4, -480.0, PI, Some(135.45));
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
    // the pole without a house
    at(&mut s, "high/marker_pole", -566.0, -506.0, 0.6, Y::Ground); chest(&mut s, -564.4, -507.0, 0.6, None);
}
/// Harvest, surface and solidity of this region's own meshes (`high/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    use Surface as F; let i = |harvest: Option<Harvest>, surface| Some(Info { harvest, surface, solid: true }); let h = |res, hp, yield_| Some(Harvest { res, hp, yield_ });
    match name { "storm_porch" => i(h(Resource::Wood, 900.0, 70), F::Wood), "snow_wall" => i(h(Resource::Brick, 320.0, 26), F::Snow), "roof_ropes" | "snow_den" => i(None, F::Snow), "fuel_sled" => i(h(Resource::Metal, 360.0, 32), F::Metal), "ski_rack" => i(h(Resource::Wood, 150.0, 14), F::Wood), "watch_desk" => i(h(Resource::Wood, 340.0, 30), F::Wood), "watch_bunk" | "rescue_sled" => i(h(Resource::Wood, 260.0, 24), F::Wood), "flag_line" => i(h(Resource::Wood, 160.0, 12), F::Wood),
        "tarn_ice" | "drift_a" | "snow_berm" => i(None, F::Snow), "cable_cabin" | "cable_cabin_steep" | "cable_tower" => i(None, F::Metal), "rope_w" | "rope_e" => Some(Info { harvest: None, surface: F::Metal, solid: false }), "crag_a" | "crag_b" => i(None, F::Rock), "crew_beach" => i(None, F::Sand), "sunk_sled" => i(h(Resource::Wood, 260.0, 24), F::Wood), "trail" | "sled_track" => Some(Info { harvest: None, surface: F::Snow, solid: false }), "snow_fence" => i(h(Resource::Wood, 240.0, 22), F::Wood), "cable_dock" => i(None, F::Wood), "storm_house" | "storm_window" | "storm_blind" => i(None, F::Concrete), "squall_hut" => i(None, F::Wood),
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
    at(&mut s, "fuel_sled", -351.6, -493.4, 0.12, Y::Ground);
    // the squall room
    at(&mut s, "watch_desk", -549.5, -476.6, Q, Y::Abs(135.4)); at(&mut s, "watch_bunk", -555.8, -473.58, 0.0, Y::Abs(135.4));
    // along the way
    at(&mut s, "snow_den", -364.0, -556.0, Q, Y::Ground); at(&mut s, "rescue_sled", -383.7, -488.0, 0.12, Y::Tilt);
    for (x, z, yaw) in [(-379.1f32, -506.6f32, 0.0f32), (-526.5, -462.4, -0.39)] { at(&mut s, "flag_line", x, z, yaw, Y::Span) }
}
