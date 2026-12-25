//! The bake gives every paint of a gun its own finish, so a gun must come apart into a short list of paints.
//! Faces that nobody can see are left out on purpose; if more than half were missing, the search for hidden faces would be wrong.
//! Takes the place of `bake_version_has_flat_paints`, which stood in the old models of the semi-automatic shotgun and the SMG.
use pal_gear::guns::*;

#[test]
fn guns_come_apart_into_a_short_list_of_paints() {
    let guns = [
        ("ar", assault_rifle::asm()), ("battle_rifle", battle_rifle::asm()), ("bullpup_rifle", bullpup_rifle::asm()), ("burst_rifle", burst_rifle::asm()), ("marksman_rifle", marksman_rifle::asm()),
        ("sniper", sniper::asm()), ("heavy_sniper", heavy_sniper::asm()), ("light_machine_gun", light_machine_gun::asm()), ("minigun", minigun::asm()), ("launcher", rocket_launcher::asm()),
        ("smg", smg::asm()), ("compact_smg", compact_smg::asm()), ("pistol", service_pistol::asm()), ("heavy_pistol", heavy_pistol::asm()), ("revolver", revolver::asm()),
        ("pump", pump_shotgun::asm()), ("tac", tactical_feed::asm()), ("heavy_shotgun", heavy_shotgun::asm()), ("combat_shotgun", combat_shotgun::asm()),
    ];
    let mut bad = vec![];
    for (name, gun) in guns {
        let whole = gun.0.tris() as usize;
        let parts = paint_parts(gun);
        let left: usize = parts.iter().map(|p| p.mesh.tris() as usize).sum();
        println!("{name}: {} paints, {left} of {whole} triangles", parts.len());
        if !(2..=20).contains(&parts.len()) || left > whole || left * 2 <= whole { bad.push(name); }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
