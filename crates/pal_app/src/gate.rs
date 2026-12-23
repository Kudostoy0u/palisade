//! Fixed pictures for the art gate (docs/ART_REVIEW.md): one item name in, the same twelve cameras every round, plus a motion strip.
//! `--headless-shot gate:<item>`; normally through crates/pal_app/scripts/gate.sh, which numbers rounds and stamps the pictures.
use crate::{autorun::Args, cheats::{put, spot}, game::Game, play::*, scene::SUN};
use pal_core::{phys::*, scene::Camera, *};
use pal_character::body::{OUTFITS_READY, OUTFIT_NAMES};
use pal_move::MoveState;
use pal_sim::Stack;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Subject { Outfit(u8), Item(ItemKind), Glider }
/// A camera that always looks the same way at the subject; "front" and "back" turn the subject, so both get the same light.
#[derive(Clone, Copy, Debug)]
pub struct GateCam { subject: Subject, /// direction the camera looks, radians
    look: f32, dist: f32 }

pub fn subject(name: &str) -> Option<Subject> {
    let n = name.to_ascii_lowercase(); if n == "glider" { return Some(Subject::Glider) }
    if let Some(i) = OUTFIT_NAMES.iter().take(OUTFITS_READY).position(|o| o.eq_ignore_ascii_case(&n)) { return Some(Subject::Outfit(i as u8)) }
    ItemKind::ALL.into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(&n) || k.mesh_name().strip_prefix("gear/") == Some(&n)).map(Subject::Item)
}
/// The commands behind one item name. Shot names are `<light>_<distance>_<side>` and `strip_00`..`strip_11`.
pub fn script(name: &str) -> Result<String, String> {
    if name == "hud" {
        let kit = "give AssaultRifle Common 1; give PumpShotgun Uncommon 2; give Medkit Rare 3; give ShieldSmall Epic 4; give Sniper Legendary 5; res 240; ammo 90; hp 74 50; press Slot1";
        return Ok(format!("play ground; freeze on; storm off; spot snow; {kit}; wait 1.2; shot snow; spot open; wait 1.2; shot grass; spot interior; wait 1.2; shot interior; press Inventory; wait 0.8; shot inventory; press Inventory; wait 0.3; press Wall; wait 0.6; shot build"));
    }
    subject(name).ok_or(format!("unknown gate item '{name}': use hud, glider, an outfit ({}) or an item such as pickaxe or AssaultRifle", OUTFIT_NAMES[..OUTFITS_READY].join(", ").to_lowercase()))?;
    let mut s = String::from("play ground; freeze on; hud off; storm off");
    for light in ["sun", "shade"] { s += &format!("; gate {name} {light}"); for side in ["front", "back"] { s += &format!("; gateface {side}; gatecam 3; wait 1.3"); for d in [1, 3, 15] { s += &format!("; gatecam {d}; wait 0.3; shot {light}_{d}m_{side}") } } }
    // Ten frames a second: running, stopping, turning round. A shot costs one frame, so 5 + 1 = 6 frames of 1/60 s.
    s += &format!("; gate {name} sun; gateface side; gatecam 3.4; wait 0.6; hold Forward 1.0; wait 0.5");
    for i in 0..12 { if i == 8 { s += "; look 180 0 0.3" } s += &format!("; shot strip_{i:02}; wait 0.0833") }
    if matches!(subject(name), Some(Subject::Outfit(_))) {
        s += "; wait 0.8; press Jump"; for i in 0..12 { s += &format!("; shot jump_{i:02}; wait 0.0833") }
        s += &format!("; gate {name} drift; gateface side; gatecam 4.4; wait 1.0; hold Forward 1.6"); for i in 0..12 { if i == 5 { s += "; look 70 0 0.5" } s += &format!("; shot drift_{i:02}; wait 0.0833") }
    }
    Ok(s)
}

pub fn run(g: &mut Game, a: &Args, cam: &mut Option<GateCam>) -> Result<(), String> {
    match a.s(0) {
        "gate" => {
            let sub = subject(a.s(1)).ok_or("unknown gate item")?; let shade = a.s(2) == "shade"; let m = g.m.as_mut().ok_or("needs a running match")?;
            let sunny = math::dir_to_yaw_pitch(-vec3(SUN.x, 0.0, SUN.z).normalize()).0 + 0.7;
            let look = if sub == Subject::Glider || a.s(2) == "drift" {
                // Nothing casts shade up there: the "shade" set looks into the sun, which shows the unlit side and light through the cloth.
                spot(m, &g.assets, "open", 0)?; let p = m.me().mv.pos + Vec3::Y * 140.0; m.sim.actors[0].mv = MoveState::spawn(p, m.yaw, MoveMode::Glide); m.settle(); if shade { sunny + std::f32::consts::PI } else { sunny }
            } else if shade { let (p, look) = shaded(m, &g.assets).ok_or("no shaded wall with a free view found")?; put(m, 0, p); look } else { spot(m, &g.assets, "open", 0)?; sunny };
            let me = &mut m.sim.actors[0]; me.slots = Default::default(); me.selected = 1; me.health = 100.0; me.outfit = 0;
            match sub { Subject::Outfit(o) => me.outfit = o, Subject::Item(ItemKind::Pickaxe) => me.selected = 0, Subject::Item(k) => me.slots[0] = Some(Stack::new(k, Rarity::Rare, 1)), Subject::Glider => {} }
            m.pitch = 0.0; *cam = Some(GateCam { subject: sub, look, dist: 3.0 })
        }
        "gatecam" => cam.as_mut().ok_or("no gate item yet")?.dist = a.num(1)?,
        "gateface" => { let c = cam.as_ref().ok_or("no gate item yet")?; let m = g.m.as_mut().ok_or("needs a running match")?;
            // Held things sit at the right hand: bring that side round so the body does not hide them.
            let turn = if matches!(c.subject, Subject::Item(_)) { 0.6 } else { 0.0 }; m.yaw = c.look + match a.s(1) { "front" => std::f32::consts::PI + turn, "back" => -turn, _ => std::f32::consts::FRAC_PI_2 } }
        o => return Err(format!("unknown command '{o}'")),
    }
    Ok(())
}
impl GateCam {
    pub fn camera(&self, g: &Game) -> Option<Camera> {
        let m = g.m.as_ref()?; let feet = m.pose(0).vis;
        let (c, pitch) = match self.subject {
            Subject::Item(_) if self.dist < 5.0 => (g.stage.actors.first().and_then(|v| v.prev_item).map_or(feet + Vec3::Y * 1.2, |(id, x)| { let a = g.assets.reg.asset(id); x.transform_point3((a.min + a.max) * 0.5) }), -0.12),
            Subject::Glider => (feet + Vec3::Y * 2.1, 0.10), _ => (feet + Vec3::Y * if self.dist < 1.5 { 1.36 } else { 0.98 }, -0.07),
        };
        let mut p = c - math::look_dir(self.look, pitch) * self.dist; p.y = p.y.max(m.sim.phys.ground(p.x, p.z) + 0.25); let (yaw, pitch) = math::dir_to_yaw_pitch((c - p).normalize_or(Vec3::NEG_Z));
        Some(Camera { pos: p, rot: math::look_rot(yaw, pitch), fov_y: 50f32.to_radians(), near: 0.05 })
    }
}
/// A spot in the shadow of a house from which a camera can back off 15 m along the wall. First match in world order, so it only moves when the towns do.
fn shaded(m: &Match, a: &crate::assets::Assets) -> Option<(Vec3, f32)> {
    let ph = &m.sim.phys; let mut c = vec![];
    for o in &a.world.objects {
        let n = &a.reg.asset(o.mesh).name; if !n.starts_with("kit/") || !n.contains("/wall") { continue }
        let out = o.rot * Vec3::NEG_Z; if out.dot(SUN) > -0.25 { continue }
        let q = o.pos + out * 1.7; let p = vec3(q.x, ph.ground(q.x, q.z), q.z); if (p.y - o.pos.y).abs() > 0.7 || p.y < 0.5 { continue }
        ph.capsule_contacts(p + Vec3::Y * 0.6, p + Vec3::Y * 1.5, 0.45, &mut c, |_| false); if !c.is_empty() { continue }
        if [0.2, 1.0, 1.9].iter().any(|h| ph.raycast(p + Vec3::Y * *h, SUN, 60.0, |_| false).is_none()) { continue }
        for s in [1.0, -1.0] { let back = (o.rot * Vec3::X * s + out * 0.12).normalize(); let e = p + back * 15.2; let e = vec3(e.x, ph.ground(e.x, e.z).max(p.y - 1.5), e.z) + Vec3::Y * 1.6; if e.y - p.y < 4.0 && ph.line_clear(p + Vec3::Y * 1.0, e, |_| false) { return Some((p, math::dir_to_yaw_pitch(-back).0)) } }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn names_and_scripts() {
        for n in ["pickaxe", "ar", "AssaultRifle", "glider", "datum"] { let s = script(n).unwrap(); assert_eq!(s.matches("shot ").count(), if n == "datum" { 48 } else { 24 }, "{n}"); assert!(s.split("; ").all(|c| c.split(' ').next().is_some_and(|w| ["play", "freeze", "hud", "storm", "gate", "gatecam", "gateface", "wait", "shot", "hold", "press", "look"].contains(&w)))) }
        assert!(script("hud").is_ok() && script("sofa").is_err()); assert_eq!(subject("Datum"), Some(Subject::Outfit(0)));
    }
}
