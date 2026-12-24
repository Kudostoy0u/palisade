//! Binary (de)serialisation of WorldData for the disk cache. Mesh ids are stored by name, so registry order may change freely.
use pal_core::{phys::HeightField, *};
use std::path::Path;

const MAGIC: u32 = 0x50414C33;
struct W(Vec<u8>);
impl W {
    fn u(&mut self, v: usize) { self.0.extend((v as u32).to_le_bytes()) }
    fn f(&mut self, v: &[f32]) { self.0.extend_from_slice(bytemuck::cast_slice(v)) }
    fn s(&mut self, s: &str) { self.u(s.len()); self.0.extend(s.as_bytes()) }
    fn px(&mut self, v: &[[u8; 4]]) { self.u(v.len()); self.0.extend_from_slice(bytemuck::cast_slice(v)) }
}
struct R<'a> { d: &'a [u8], p: usize }
impl<'a> R<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> { let s = self.d.get(self.p..self.p.checked_add(n)?)?; self.p += n; Some(s) }
    fn u(&mut self) -> Option<usize> { Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize) }
    fn f(&mut self) -> Option<f32> { Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn v2(&mut self) -> Option<Vec2> { Some(vec2(self.f()?, self.f()?)) }
    fn v3(&mut self) -> Option<Vec3> { Some(vec3(self.f()?, self.f()?, self.f()?)) }
    fn s(&mut self) -> Option<String> { let n = self.u()?; String::from_utf8(self.take(n)?.to_vec()).ok() }
    fn px(&mut self) -> Option<Vec<[u8; 4]>> { let n = self.u()?; Some(self.take(n.checked_mul(4)?)?.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()) }
}
fn surface(i: u8) -> Option<Surface> { use Surface::*; [Grass, Dirt, Sand, Rock, Snow, Wood, Brick, Metal, Concrete, Glass, Foliage, Fabric, Water, Flesh, Shield].get(i as usize).copied() }
fn resource(i: u8) -> Option<Resource> { [Resource::Wood, Resource::Brick, Resource::Metal].get(i as usize).copied() }

pub fn save(w: &WorldData, reg: &MeshRegistry, path: &Path) -> std::io::Result<()> {
    let mut o = W(Vec::with_capacity(32 << 20)); let t = &w.terrain;
    o.u(MAGIC as usize); o.u(t.hf.n); o.f(&[t.hf.spacing, t.hf.origin.x, t.hf.origin.y]); o.u(t.hf.h.len()); o.f(&t.hf.h);
    o.px(&t.splat_a); o.px(&t.splat_b); o.px(&t.tint);
    // mesh name table
    let mut table: Vec<MeshId> = vec![]; let mut index = std::collections::HashMap::new();
    for ob in &w.objects { index.entry(ob.mesh).or_insert_with(|| { table.push(ob.mesh); table.len() - 1 }); }
    o.u(table.len()); for m in &table { o.s(&reg.asset(*m).name) }
    o.u(w.objects.len());
    for ob in &w.objects {
        o.u(index[&ob.mesh]); o.f(&ob.pos.to_array()); o.f(&ob.rot.to_array()); o.f(&[ob.scale]); o.0.extend(ob.tint);
        let h = ob.harvest; o.0.extend([ob.surface as u8, ob.solid as u8, h.map_or(255, |h| h.res as u8), 0]);
        o.f(&[h.map_or(0.0, |h| h.hp)]); o.u(h.map_or(0, |h| h.yield_ as usize));
    }
    o.u(w.loot.len()); for l in &w.loot { o.f(&l.pos.to_array()); o.f(&[l.yaw]); o.u(l.kind as usize) }
    o.u(w.pois.len()); for p in &w.pois { o.s(&p.name); o.f(&[p.pos.x, p.pos.y, p.radius]); o.u(p.named as usize) }
    o.u(w.water.len()); for b in &w.water { o.f(&[b.center.x, b.center.y, b.half.x, b.half.y, b.level]) }
    o.u(w.map.w as usize); o.u(w.map.h as usize); o.px(&w.map.px); o.f(&w.lobby.to_array()); o.u(MAGIC as usize);
    crate::paths::write_atomic(path, &o.0)
}
/// None on any mismatch or damage; the caller regenerates.
pub fn load(path: &Path, reg: &MeshRegistry) -> Option<WorldData> {
    let d = std::fs::read(path).ok()?; let mut r = R { d: &d, p: 0 };
    if r.u()? != MAGIC as usize { return None }
    let n = r.u()?; let spacing = r.f()?; let origin = r.v2()?; let hn = r.u()?; if hn != n * n { return None }
    let h = r.take(hn * 4)?.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let terrain = Terrain { hf: HeightField { n, spacing, origin, h }, splat_a: r.px()?, splat_b: r.px()?, tint: r.px()? };
    let table = (0..r.u()?).map(|_| r.s().and_then(|s| reg.get(&s))).collect::<Option<Vec<_>>>()?;
    let mut objects = vec![];
    for _ in 0..r.u()? {
        let mesh = *table.get(r.u()?)?; let pos = r.v3()?; let rot = Quat::from_xyzw(r.f()?, r.f()?, r.f()?, r.f()?); let scale = r.f()?; let tint = r.take(4)?.try_into().ok()?; let b = r.take(4)?; let hp = r.f()?; let y = r.u()?;
        objects.push(WorldObject { mesh, pos, rot, scale, tint, harvest: if b[2] == 255 { None } else { Some(Harvest { res: resource(b[2])?, hp, yield_: y as u16 }) }, surface: surface(b[0])?, solid: b[1] != 0 })
    }
    let mut loot = vec![]; for _ in 0..r.u()? { loot.push(LootSpot { pos: r.v3()?, yaw: r.f()?, kind: *[LootKind::Floor, LootKind::Chest, LootKind::AmmoBox, LootKind::Bonded].get(r.u()?)? }) }
    let mut pois = vec![]; for _ in 0..r.u()? { pois.push(Poi { name: r.s()?, pos: r.v2()?, radius: r.f()?, named: r.u()? != 0 }) }
    let mut water = vec![]; for _ in 0..r.u()? { water.push(WaterBody { center: r.v2()?, half: r.v2()?, level: r.f()? }) }
    let map = Image { w: r.u()? as u32, h: r.u()? as u32, px: r.px()? }; let lobby = r.v3()?;
    (r.u()? == MAGIC as usize && map.px.len() == (map.w * map.h) as usize).then_some(WorldData { terrain, objects, loot, pois, water, map, lobby })
}
#[cfg(test)]
mod t { use super::*;
    #[test] fn round_trip_and_truncation() {
        let mut reg = MeshRegistry::new(); let id = reg.add("a", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]);
        let w = WorldData { terrain: Terrain { hf: HeightField::flat(9, 2.0, 3.5), splat_a: vec![[1, 2, 3, 4]; 81], splat_b: vec![[0; 4]; 81], tint: vec![[128; 4]; 81] },
            objects: vec![WorldObject { mesh: id, pos: vec3(1., 2., 3.), rot: Quat::from_rotation_y(0.4), scale: 1.5, tint: [9, 8, 7, 6], harvest: Some(Harvest { res: Resource::Brick, hp: 200.0, yield_: 33 }), surface: Surface::Rock, solid: true }],
            loot: vec![LootSpot { pos: Vec3::X, yaw: 1.0, kind: LootKind::Chest }], pois: vec![Poi { name: "Tern Quay".into(), pos: vec2(4., 5.), radius: 60.0, named: true }], water: vec![WaterBody { center: Vec2::ONE, half: Vec2::ONE, level: 4.0 }], map: Image::new(4, 4), lobby: Vec3::Y };
        let p = std::env::temp_dir().join(format!("pal_world_test_{}.bin", std::process::id())); save(&w, &reg, &p).unwrap(); let l = load(&p, &reg).unwrap();
        assert_eq!(l.objects[0].pos, w.objects[0].pos); assert_eq!(l.objects[0].harvest.unwrap().yield_, 33); assert_eq!(l.pois[0].name, "Tern Quay"); assert_eq!(l.terrain.hf.at(3, 3), 3.5); assert_eq!(l.loot[0].kind, LootKind::Chest);
        let d = std::fs::read(&p).unwrap(); std::fs::write(&p, &d[..d.len() - 9]).unwrap(); assert!(load(&p, &reg).is_none()); let _ = std::fs::remove_file(&p);
    } }
