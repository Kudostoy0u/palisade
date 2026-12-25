//! Things in the world that change now and then. The server keeps a version of each and repeats the newest one until the client has confirmed it, so nothing
//! has to arrive in order, nothing old is ever resent, and joining late is the same as having missed everything.
use crate::{bits::*, fields::*, state::*};
use glam::*;
use pal_build::SlotKey;
use pal_core::*;
use pal_sim::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Class { Player, Piece, Chest, Supply, Object, Pickup, Projectile, Door, Store, Food, /// one of the sandbox's records, by its place in their list
    Record }
pub const CLASSES: [Class; 11] = [Class::Player, Class::Piece, Class::Chest, Class::Supply, Class::Object, Class::Pickup, Class::Projectile, Class::Door, Class::Store, Class::Food, Class::Record];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Player { pub alive: bool, pub kills: u32, pub place: u32, pub bot: bool, pub outfit: u8, pub team: u8, /// of the gun that eliminated him, for the colour in the feed
    pub out_by: Option<Rarity>, pub name: [u8; 24] }
impl Player { pub fn text(&self) -> String { let n = self.name.iter().position(|b| *b == 0).unwrap_or(24); String::from_utf8_lossy(&self.name[..n]).into_owned() }
    pub fn name_of(s: &str) -> [u8; 24] { let mut o = [0; 24]; let mut n = 0; for c in s.chars() { let l = c.len_utf8(); if n + l > 24 { break } c.encode_utf8(&mut o[n..]); n += l } o } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieceState { pub key: SlotKey, pub rot: u8, pub res: Resource, pub mask: u16, pub hp: f32, pub built: f32, pub owner: u32 }
impl Default for PieceState { fn default() -> Self { PieceState { key: SlotKey { kind: PieceKind::Wall, cell: IVec3::ZERO, edge: 0 }, rot: 0, res: Resource::Wood, mask: 0, hp: 0.0, built: 0.0, owner: 0 } } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChestState { pub pos: Vec3, pub opened: bool, /// which lockers are bonded is drawn anew in every match: the player learns it on coming near
    pub bonded: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SupplyState { pub pos: Vec3, pub ground: f32, pub landed: bool, pub opened: bool, pub cut: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickupState { pub item: ItemKind, pub rarity: Rarity, pub count: u32, pub mag: u32, pub pos: Vec3, pub vel: Vec3, pub resting: bool }
impl Default for PickupState { fn default() -> Self { PickupState { item: ItemKind::Pickaxe, rarity: Rarity::Common, count: 0, mag: 0, pos: Vec3::ZERO, vel: Vec3::ZERO, resting: false } } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell { pub item: ItemKind, pub rarity: Rarity, pub owner: u32, pub pos: Vec3, pub vel: Vec3, pub fuse: f32, pub age: f32 }
impl Default for Shell { fn default() -> Self { Shell { item: ItemKind::Pickaxe, rarity: Rarity::Common, owner: 0, pos: Vec3::ZERO, vel: Vec3::ZERO, fuse: 0.0, age: 0.0 } } }
/// `goal` and `angle` in radians from shut
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoorState { pub goal: f32, pub angle: f32, pub fast: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StoreState { pub done: bool, pub gone: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoodState { pub gone: bool, pub moved: bool, pub pos: Vec3 }

impl Fields for Player { fn visit(&mut self, c: &mut Cx) { c.b(&mut self.alive); c.u(&mut self.kills, 8); c.u(&mut self.place, 8); c.b(&mut self.bot); c.u8(&mut self.outfit, 5); c.u8(&mut self.team, 7); let mut has = self.out_by.is_some(); c.b(&mut has); let mut r = self.out_by.unwrap_or(Rarity::Common); rarity(c, &mut r); self.out_by = has.then_some(r); for b in &mut self.name { c.u8(b, 8) } } }
impl Fields for PieceState { fn visit(&mut self, c: &mut Cx) { let k = &mut self.key; kind(c, &mut k.kind); for (v, o, n) in [(&mut k.cell.x, 512, 10), (&mut k.cell.y, 8, 6), (&mut k.cell.z, 512, 10)] { let mut x = (*v + o) as u32; c.u(&mut x, n); *v = x as i32 - o }
    c.u8(&mut k.edge, 1); c.u8(&mut self.rot, 2); res(c, &mut self.res); c.u16(&mut self.mask, 9); c.q(&mut self.hp, 0.0, 511.0, 11); c.q(&mut self.built, 0.0, 1.0, 8); c.actor(&mut self.owner) } }
impl Fields for ChestState { fn visit(&mut self, c: &mut Cx) { c.raw3(&mut self.pos); c.b(&mut self.opened); c.b(&mut self.bonded) } }
impl Fields for SupplyState { fn visit(&mut self, c: &mut Cx) { c.raw3(&mut self.pos); c.raw(&mut self.ground); c.b(&mut self.landed); c.b(&mut self.opened); c.b(&mut self.cut) } }
impl Fields for PickupState { fn visit(&mut self, c: &mut Cx) { item(c, &mut self.item); rarity(c, &mut self.rarity); c.u(&mut self.count, 10); c.u(&mut self.mag, 8); c.pos(&mut self.pos); c.b(&mut self.resting); c.vel(&mut self.vel) } }
impl Fields for Shell { fn visit(&mut self, c: &mut Cx) { item(c, &mut self.item); rarity(c, &mut self.rarity); c.actor(&mut self.owner); c.pos(&mut self.pos); c.raw3(&mut self.vel); c.q(&mut self.fuse, 0.0, 8.0, 9); c.q(&mut self.age, 0.0, 8.0, 9) } }
impl Fields for DoorState { fn visit(&mut self, c: &mut Cx) { c.q(&mut self.goal, -3.0, 3.0, 13); c.q(&mut self.angle, -3.0, 3.0, 13); c.b(&mut self.fast) } }
impl Fields for StoreState { fn visit(&mut self, c: &mut Cx) { c.b(&mut self.done); c.b(&mut self.gone) } }
impl Fields for FoodState { fn visit(&mut self, c: &mut Cx) { c.b(&mut self.gone); c.b(&mut self.moved); c.pos(&mut self.pos) } }

/// The newest state of one thing. `Gone` = it is not there (any more). `Back` = an object that was gone stands again, as the island was built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing { Gone, Player(Player), Piece(PieceState), Chest(ChestState), Supply(SupplyState), Pickup(PickupState), Projectile(Shell), Door(DoorState), Store(StoreState), Food(FoodState), Back, Record(pal_sandbox::Told) }
impl Thing {
    pub fn write(&self, w: &mut Writer) {
        fn p<T: Fields + Clone>(w: &mut Writer, t: &T) { put_all(w, &T::widths(), &t.pack()) }
        w.bit(!matches!(self, Thing::Gone)); match self { Thing::Gone | Thing::Back => {} Thing::Player(t) => p(w, t), Thing::Piece(t) => p(w, t), Thing::Chest(t) => p(w, t), Thing::Supply(t) => p(w, t), Thing::Pickup(t) => p(w, t), Thing::Projectile(t) => p(w, t), Thing::Door(t) => p(w, t), Thing::Store(t) => p(w, t), Thing::Food(t) => p(w, t), Thing::Record(t) => put_delta(w, &pal_sandbox::Told::widths(), &[], &t.pack()) }
    }
    pub fn read(r: &mut Reader, c: Class, me: u32) -> Option<Thing> {
        fn g<T: Fields>(r: &mut Reader, me: u32) -> Option<T> { Some(T::unpack_for(&get_all(r, &T::widths())?, me)) } if !r.bit()? { return Some(Thing::Gone) }
        Some(match c { Class::Player => Thing::Player(g(r, me)?), Class::Piece => Thing::Piece(g(r, me)?), Class::Chest => Thing::Chest(g(r, me)?), Class::Supply => Thing::Supply(g(r, me)?), Class::Object => Thing::Back, Class::Pickup => Thing::Pickup(g(r, me)?), Class::Projectile => Thing::Projectile(g(r, me)?), Class::Door => Thing::Door(g(r, me)?), Class::Store => Thing::Store(g(r, me)?), Class::Food => Thing::Food(g(r, me)?), Class::Record => Thing::Record(pal_sandbox::Told::unpack(&get_delta(r, &pal_sandbox::Told::widths(), &[])?)) })
    }
}
/// The state of one of the simulation's own things, now. Doors, stores, food and records belong to other crates.
pub fn of_sim(s: &Sim, c: Class, id: u32) -> Option<Thing> {
    let k = id as usize; Some(match c {
        Class::Player => { let a = s.actors.get(k)?; Thing::Player(Player { alive: a.alive, kills: a.kills, place: a.place, bot: a.bot, outfit: a.outfit, team: 0, out_by: a.out_by, name: Player::name_of(&a.name) }) }
        Class::Piece => s.build.pieces.get(&id).map_or(Thing::Gone, |p| Thing::Piece(PieceState { key: p.key, rot: p.rot, res: p.res, mask: p.mask, hp: p.hp, built: p.built, owner: p.owner })),
        Class::Chest => { let c = s.chests.get(k)?; Thing::Chest(ChestState { pos: c.pos, opened: c.opened, bonded: c.bonded }) } Class::Supply => { let x = s.supplies.get(k)?; Thing::Supply(SupplyState { pos: x.pos, ground: x.ground_y, landed: x.landed, opened: x.opened, cut: x.hp <= 0.0 }) }
        Class::Object => Thing::Gone, _ => return None })
}
pub fn pickup(p: &Pickup) -> Thing { Thing::Pickup(PickupState { item: p.stack.item, rarity: p.stack.rarity, count: p.stack.count, mag: p.stack.mag, pos: p.pos, vel: p.vel, resting: p.resting }) }
pub fn shell(p: &Projectile) -> Thing { Thing::Projectile(Shell { item: p.item, rarity: p.rarity, owner: p.owner, pos: p.pos, vel: p.vel, fuse: p.fuse, age: p.age }) }
