//! Every action, where it applies, its default buttons, and the bindings table with conflict checks.
//!
//! One button may do different things in different situations (layers). Inside one layer it must do one thing. An action that lives only
//! in building or editing takes the button there from an action that also works while fighting: that is how a trigger can fire and
//! also place a ramp. Two actions of equal standing on one button in one layer are a conflict.
use crate::keys::*;

/// Situation bits. Exactly one of them applies during play, `MENU` applies on every other screen.
pub mod layer { pub const FIGHT: u8 = 1; /// fighting with something to pick up or open in reach
    pub const NEAR: u8 = 2; pub const BUILD: u8 = 4; pub const EDIT: u8 = 8; pub const MENU: u8 = 16; /// at the wheel of a vehicle; passengers are `FIGHT` or `NEAR`
    pub const DRIVE: u8 = 32; pub const ON_FOOT: u8 = 15; pub const PLAY: u8 = 47; pub const ALL: u8 = 63; }
use layer::*;
const FN: u8 = FIGHT | NEAR | DRIVE;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Group { Move, Fight, Items, Build, Interface, Menus }
impl Group { pub const ALL: [Group; 6] = [Group::Move, Group::Fight, Group::Items, Group::Build, Group::Interface, Group::Menus];
    pub fn label(self) -> &'static str { ["Movement", "Fighting", "Items", "Building", "Interface", "Menus"][self as usize] } }
/// Keyboard and mouse count as one device: they are used together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Device { Keys, Pad }

struct Row { group: Group, label: &'static str, keys: u8, pad: u8, dk: [&'static str; 2], dp: [Option<PadBtn>; 2] }
macro_rules! acts { ($($n:ident $g:ident $l:literal, $k:expr, $p:expr, [$a:literal $b:literal], [$c:expr, $d:expr];)*) => {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] #[repr(u8)] pub enum Act { $($n),* }
    pub const ACTS: &[Act] = &[$(Act::$n),*];
    const NAMES: &[&str] = &[$(stringify!($n)),*];
    static ROWS: &[Row] = { #[allow(unused_imports)] use PadBtn::*; &[$(Row { group: Group::$g, label: $l, keys: $k, pad: $p, dk: [$a, $b], dp: [$c, $d] }),*] };
} }
acts! {
    Forward Move "Move forward", PLAY, 0, ["KeyW" "ArrowUp"], [None, None]; Back Move "Move back", PLAY, 0, ["KeyS" "ArrowDown"], [None, None];
    Left Move "Move left", PLAY, 0, ["KeyA" "ArrowLeft"], [None, None]; Right Move "Move right", PLAY, 0, ["KeyD" "ArrowRight"], [None, None];
    Jump Move "Jump", PLAY, PLAY, ["Space" ""], [Some(South), None]; Sprint Move "Sprint", PLAY, PLAY, ["ShiftLeft" ""], [Some(L3), None]; Crouch Move "Crouch", PLAY, PLAY, ["ControlLeft" "KeyC"], [Some(R3), None];
    Fire Fight "Fire", PLAY, PLAY, ["Mouse1" ""], [Some(R2), None]; Ads Fight "Aim", FN | EDIT, FN | EDIT, ["Mouse2" ""], [Some(L2), None];
    Reload Fight "Reload", FN, FN, ["KeyR" ""], [Some(West), None]; Use Items "Pick up or open", FN | BUILD, FN, ["KeyE" ""], [Some(West), None];
    Pickaxe Items "Pickaxe", PLAY, PLAY, ["KeyF" ""], [Some(North), None];
    Slot1 Items "Slot 1", PLAY, PLAY, ["Digit1" ""], [None, None]; Slot2 Items "Slot 2", PLAY, PLAY, ["Digit2" ""], [None, None]; Slot3 Items "Slot 3", PLAY, PLAY, ["Digit3" ""], [None, None]; Slot4 Items "Slot 4", PLAY, PLAY, ["Digit4" ""], [None, None]; Slot5 Items "Slot 5", PLAY, PLAY, ["Digit5" ""], [None, None];
    NextItem Items "Next item", PLAY, FN | BUILD, ["WheelDown" ""], [Some(R1), None]; PrevItem Items "Previous item", PLAY, FN | BUILD, ["WheelUp" ""], [Some(L1), None]; Drop Items "Drop item", FN, FN, ["KeyH" ""], [Some(Down), None];
    BuildMode Build "Build mode", ON_FOOT, FIGHT | NEAR | BUILD, ["KeyB" ""], [Some(East), None];
    Wall Build "Wall", ON_FOOT, BUILD, ["KeyQ" "Mouse5"], [Some(L2), None]; Floor Build "Floor", ON_FOOT, BUILD, ["KeyZ" ""], [Some(R1), None]; Ramp Build "Ramp", ON_FOOT, BUILD, ["KeyX" "Mouse4"], [Some(R2), None]; Pyramid Build "Pyramid", ON_FOOT, BUILD, ["KeyV" ""], [Some(L1), None];
    Rotate Build "Rotate piece", BUILD, BUILD, ["KeyR" ""], [Some(West), None]; Material Build "Change material", BUILD, BUILD, ["Mouse2" "KeyT"], [Some(North), None]; Edit Build "Edit piece", ON_FOOT, BUILD | EDIT, ["KeyG" ""], [Some(R3), None];
    Map Interface "Map", ALL, ALL, ["KeyM" ""], [Some(View), Some(Touchpad)]; Inventory Interface "Backpack", ALL, ALL, ["Tab" "KeyI"], [Some(Up), None]; Gesture Interface "Gesture", ON_FOOT | MENU, ON_FOOT, ["KeyN" ""], [Some(Left), None]; Menu Interface "Pause menu", ALL, ALL, ["Escape" ""], [Some(Menu), None];
    Fullscreen Interface "Full screen", ALL, ALL, ["F11" ""], [None, None]; Perf Interface "Performance display", ALL, ALL, ["F3" ""], [None, None]; Screenshot Interface "Screenshot", ALL, ALL, ["F12" ""], [Some(Share), None];
    MenuUp Menus "Up", MENU, MENU, ["ArrowUp" ""], [Some(Up), None]; MenuDown Menus "Down", MENU, MENU, ["ArrowDown" ""], [Some(Down), None]; MenuLeft Menus "Left", MENU, MENU, ["ArrowLeft" ""], [Some(Left), None]; MenuRight Menus "Right", MENU, MENU, ["ArrowRight" ""], [Some(Right), None];
    MenuAccept Menus "Choose", MENU, MENU, ["Enter" "NumpadEnter"], [Some(South), None]; MenuBack Menus "Back", MENU, MENU, ["Backspace" ""], [Some(East), None]; MenuAlt Menus "Reset or special", MENU, MENU, ["KeyR" ""], [Some(North), None];
    MenuPrev Menus "Previous page", MENU, MENU, ["KeyQ" "PageUp"], [Some(L1), None]; MenuNext Menus "Next page", MENU, MENU, ["KeyE" "PageDown"], [Some(R1), None];
    GestureMenu Menus "Gesture on Home", 0, MENU, ["" ""], [Some(R3), None];
    Accelerate Move "Accelerate", 0, DRIVE, ["" ""], [Some(R2), None]; Brake Move "Brake or reverse", 0, DRIVE, ["" ""], [Some(L2), None];
}
pub const ACT_N: usize = ACTS.len();
const _: () = assert!(ACT_N <= 64);
impl Act {
    pub fn name(self) -> &'static str { NAMES[self as usize] }
    pub fn parse(s: &str) -> Option<Act> { NAMES.iter().position(|n| n.eq_ignore_ascii_case(s)).map(|i| ACTS[i]) }
    pub fn label(self) -> &'static str { ROWS[self as usize].label }
    pub fn group(self) -> Group { ROWS[self as usize].group }
    /// Situations in which the action can happen; 0 = the device does it another way (sticks move the player).
    pub fn layers(self, d: Device) -> u8 { let r = &ROWS[self as usize]; match d { Device::Keys => r.keys, Device::Pad => r.pad } }
    /// Without a button for these the player could get stuck in a screen.
    pub fn essential(self) -> bool { matches!(self, Act::Menu | Act::MenuUp | Act::MenuDown | Act::MenuLeft | Act::MenuRight | Act::MenuAccept | Act::MenuBack) }
}
/// A set of actions.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct ActSet(pub u64);
impl ActSet {
    pub const fn of(a: &[Act]) -> ActSet { let mut s = 0; let mut i = 0; while i < a.len() { s |= 1 << a[i] as u64; i += 1 } ActSet(s) }
    pub fn has(self, a: Act) -> bool { self.0 >> a as u64 & 1 == 1 }
    pub fn add(&mut self, a: Act) { self.0 |= 1 << a as u64 }
    pub fn remove(&mut self, a: Act) { self.0 &= !(1 << a as u64) }
    pub fn meets(self, o: ActSet) -> bool { self.0 & o.0 != 0 }
    pub fn iter(self) -> impl Iterator<Item = Act> { ACTS.iter().copied().filter(move |a| self.has(*a)) }
}
impl std::fmt::Debug for ActSet { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_set().entries(self.iter()).finish() } }

#[derive(Clone, PartialEq, Debug)]
pub struct Conflict { pub btn: Btn, pub a: Act, pub b: Act, pub layers: u8 }
fn layer_words(l: u8) -> String {
    let mut v = vec![]; if l & (FIGHT | NEAR) != 0 { v.push("fighting") } if l & BUILD != 0 { v.push("building") } if l & EDIT != 0 { v.push("editing") } if l & DRIVE != 0 { v.push("driving") } if l & MENU != 0 { v.push("in menus") }
    match v.len() { 0 => String::new(), 1 => v[0].into(), n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]) }
}
impl Conflict { pub fn message(&self, f: Family) -> String { format!("{} does both {} and {} while {}.", self.btn.readable(f), self.a.label(), self.b.label(), layer_words(self.layers)).replace("while in menus", "in menus") } }
/// What to do with an action that already uses the button.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Resolve { /// the other action gets the button this one gives up
    Swap, /// the other action loses the button
    Take, /// both keep it
    Both }
/// Outcome of trying a button before committing to it.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Check { /// actions that would fire together with it
    pub conflicts: Vec<Act>, /// ready-to-show sentence: a clash, or a note that the button changes meaning while building
    pub message: Option<String>, /// not allowed at all; `message` says why
    pub refused: bool }

#[derive(Clone, PartialEq, Debug)]
pub struct Bindings { keys: Vec<[Option<Btn>; 2]>, pad: Vec<[Option<Btn>; 2]> }
impl Default for Bindings { fn default() -> Self { Bindings { keys: ROWS.iter().map(|r| r.dk.map(Btn::parse)).collect(), pad: ROWS.iter().map(|r| r.dp.map(|p| p.map(Btn::Pad))).collect() } } }
impl Bindings {
    fn tab(&self, d: Device) -> &Vec<[Option<Btn>; 2]> { match d { Device::Keys => &self.keys, Device::Pad => &self.pad } }
    fn tab_mut(&mut self, d: Device) -> &mut Vec<[Option<Btn>; 2]> { match d { Device::Keys => &mut self.keys, Device::Pad => &mut self.pad } }
    fn dev(b: Btn) -> Device { if b.is_pad() { Device::Pad } else { Device::Keys } }
    pub fn slots(&self, a: Act, d: Device) -> [Option<Btn>; 2] { self.tab(d)[a as usize] }
    /// Buttons on a device, first slot first.
    pub fn on(&self, a: Act, d: Device) -> impl Iterator<Item = Btn> { self.slots(a, d).into_iter().flatten() }
    /// Replace both slots without checks (files, tests). More than two buttons: the first two count.
    pub fn set(&mut self, a: Act, d: Device, b: &[Btn]) { let mut it = b.iter().copied().filter(|b| Self::dev(*b) == d && !matches!(b, Btn::Script(_))); let x = it.next(); let y = it.find(|y| Some(*y) != x); self.tab_mut(d)[a as usize] = [x, y] }
    /// Short text of the first keyboard or mouse button, `--` when there is none.
    pub fn label(&self, a: Act) -> String { self.label_on(a, Device::Keys, Family::Letters) }
    pub fn label_on(&self, a: Act, d: Device, f: Family) -> String { self.on(a, d).next().map_or_else(|| "--".into(), |b| b.label_on(f)) }
    pub fn glyph(&self, a: Act, d: Device, f: Family) -> Option<Glyph> { self.on(a, d).next().map(|b| b.glyph(f)) }
    /// What a button means in one situation. This is the only place that decides it.
    pub fn resolve(&self, b: Btn, l: u8) -> ActSet {
        if let Btn::Script(a) = b { return ActSet::of(&[a]) }
        let d = Self::dev(b); let (mut all, mut special) = (ActSet::default(), ActSet::default());
        for (a, s) in ACTS.iter().zip(self.tab(d)) { if s.contains(&Some(b)) { let k = a.layers(d); if k & l != 0 { all.add(*a); if k & FIGHT == 0 { special.add(*a) } } } }
        if special.0 != 0 { return special }
        // One button for "pick up" and "reload" is comfortable and unambiguous: something in reach decides.
        if all.has(Act::Use) && all.has(Act::Reload) { all.remove(if l & (NEAR | DRIVE) != 0 { Act::Reload } else { Act::Use }) }
        all
    }
    /// True when the button means different things in different situations of play.
    pub fn varies(&self, b: Btn) -> bool { let f = self.resolve(b, FIGHT); [NEAR, BUILD, EDIT, DRIVE].iter().any(|l| self.resolve(b, *l) != f) }
    pub fn conflicts(&self) -> Vec<Conflict> {
        let mut seen: Vec<Btn> = vec![]; let mut out: Vec<Conflict> = vec![];
        for b in self.keys.iter().chain(&self.pad).flatten().flatten() { if seen.contains(b) { continue } seen.push(*b);
            for l in [FIGHT, NEAR, BUILD, EDIT, DRIVE, MENU] { let v: Vec<Act> = self.resolve(*b, l).iter().collect();
                for i in 0..v.len() { for j in i + 1..v.len() { match out.iter_mut().find(|c| c.btn == *b && c.a == v[i] && c.b == v[j]) { Some(c) => c.layers |= l, None => out.push(Conflict { btn: *b, a: v[i], b: v[j], layers: l }) } } } } }
        out
    }
    /// Actions without any button on a device that can perform them.
    pub fn unbound(&self, d: Device) -> Vec<Act> { ACTS.iter().copied().filter(|a| a.layers(d) != 0 && self.slots(*a, d) == [None, None]).collect() }
    /// Try `b` for an action without changing anything.
    pub fn check(&self, a: Act, slot: usize, b: Btn, f: Family) -> Check {
        let d = Self::dev(b); let no = |m: String| Check { message: Some(m), refused: true, ..Default::default() };
        if a.layers(d) == 0 { return no(match d { Device::Pad => format!("{} is on the left stick of a controller.", a.label()), Device::Keys => format!("On the keyboard, the move keys do {}.", a.label()) }) }
        if matches!(b, Btn::Script(_)) { return no("That is not a button.".into()) }
        if a != Act::Menu && (b == Btn::Pad(PadBtn::Menu) || Some(b) == Btn::key("Escape")) { return no(format!("{} always opens the pause menu.", b.readable(f))) }
        if a.essential() && matches!(b, Btn::WheelUp | Btn::WheelDown) { return no("The wheel already scrolls in menus.".into()) }
        let mut t = self.clone(); t.put(a, slot, b); let c: Vec<Conflict> = t.conflicts().into_iter().filter(|c| c.btn == b && (c.a == a || c.b == a)).collect();
        if !c.is_empty() { let l = c.iter().fold(0, |l, c| l | c.layers); let conflicts: Vec<Act> = c.iter().map(|c| if c.a == a { c.b } else { c.a }).collect(); let n = conflicts.iter().map(|a| a.label()).collect::<Vec<_>>().join(" and ");
            return Check { message: Some(format!("{} is already {}. Both would happen {}{}.", b.readable(f), n, if l == MENU { "" } else { "while " }, layer_words(l))), conflicts, refused: false } }
        // Not a clash, but worth saying: the button changes meaning while building or editing.
        for l in [BUILD, EDIT, DRIVE] { let (was, now) = (self.resolve(b, l), t.resolve(b, l)); if let (Some(o), true) = (was.iter().find(|o| *o != a && !now.has(*o)), now.has(a)) { return Check { message: Some(format!("While {}, {} will be {} instead of {}.", layer_words(l), b.readable(f), a.label(), o.label())), ..Default::default() } }
            if let (false, Some(o)) = (now.has(a), now.iter().find(|o| a.layers(d) & l != 0 && !(matches!(a, Act::Use | Act::Reload) && matches!(o, Act::Use | Act::Reload)))) { return Check { message: Some(format!("While {}, {} stays {}.", layer_words(l), b.readable(f), o.label())), ..Default::default() } } }
        Check::default()
    }
    fn put(&mut self, a: Act, slot: usize, b: Btn) { let s = &mut self.tab_mut(Self::dev(b))[a as usize]; let i = slot.min(1); if s[1 - i] == Some(b) { s[1 - i] = s[i] } s[i] = Some(b) }
    fn strip(&mut self, a: Act, b: Btn) { for s in &mut self.tab_mut(Self::dev(b))[a as usize] { if *s == Some(b) { *s = None } } }
    /// Give `b` to an action. Err explains a refusal; nothing changed then.
    pub fn assign(&mut self, a: Act, slot: usize, b: Btn, how: Resolve, f: Family) -> Result<(), String> {
        let c = self.check(a, slot, b, f); if c.refused { return Err(c.message.unwrap_or_default()) }
        let d = Self::dev(b); let old = self.slots(a, d)[slot.min(1)]; let mut t = self.clone(); t.put(a, slot, b);
        if how != Resolve::Both { for o in &c.conflicts {
            t.strip(*o, b);
            if let (Resolve::Swap, Some(x)) = (how, old.filter(|x| *x != b)) { if t.check(*o, 0, x, f).conflicts.is_empty() { let i = t.slots(*o, d).iter().position(|s| s.is_none()).unwrap_or(0); t.put(*o, i, x) } }
            if o.essential() && t.slots(*o, d) == [None, None] { return Err(format!("{} needs a button. Give it another one first.", o.label())) }
        } }
        *self = t; Ok(())
    }
    pub fn clear(&mut self, a: Act, d: Device, slot: usize) -> Result<(), String> {
        let s = &mut self.tab_mut(d)[a as usize]; let i = slot.min(1); if a.essential() && s[1 - i].is_none() { return Err(format!("{} needs a button. Choose another one instead.", a.label())) }
        s[i] = None; if i == 0 { s.swap(0, 1) } Ok(())
    }
    /// Back to the default for one action. Other actions that hold those buttons keep them: look at `conflicts()`.
    pub fn reset(&mut self, a: Act, d: Device) { let def = Bindings::default(); self.tab_mut(d)[a as usize] = def.slots(a, d) }
    pub fn reset_all(&mut self, d: Device) { let def = Bindings::default(); *self.tab_mut(d) = def.tab(d).clone() }
    pub fn is_default(&self, a: Act, d: Device) -> bool { Bindings::default().slots(a, d) == self.slots(a, d) }
    /// Files can be damaged by hand: essential actions always get a button back.
    pub fn repair(&mut self) { for a in ACTS { for d in [Device::Keys, Device::Pad] { if a.essential() && self.slots(*a, d) == [None, None] { self.reset(*a, d) } } } }
}
#[cfg(test)]
mod t { use super::*; use Device::*;
    fn k(s: &str) -> Btn { Btn::parse(s).unwrap() } const L: Family = Family::Letters;
    #[test] fn defaults_are_complete_and_clean() {
        let b = Bindings::default(); assert_eq!(b.conflicts(), vec![]);
        for a in ACTS { assert_eq!(Act::parse(a.name()), Some(*a)); for s in ROWS[*a as usize].dk { assert!(s.is_empty() || Btn::parse(s).is_some(), "{s}") } assert!(a.label().len() < 24) }
        assert_eq!(b.unbound(Keys), vec![]); assert_eq!(b.unbound(Pad), [Act::Slot1, Act::Slot2, Act::Slot3, Act::Slot4, Act::Slot5, Act::Fullscreen, Act::Perf]);
        // Every fast building action sits on a trigger, bumper or stick click: thumbs never leave the sticks.
        for a in [Act::Wall, Act::Floor, Act::Ramp, Act::Pyramid, Act::Edit] { assert!(b.on(a, Pad).all(|b| matches!(b, Btn::Pad(PadBtn::L1 | PadBtn::R1 | PadBtn::L2 | PadBtn::R2 | PadBtn::R3)))) }
    }
    #[test] fn one_trigger_two_meanings() {
        let b = Bindings::default(); let r2 = Btn::Pad(PadBtn::R2); assert_eq!(b.resolve(r2, FIGHT), ActSet::of(&[Act::Fire])); assert_eq!(b.resolve(r2, BUILD), ActSet::of(&[Act::Ramp])); assert_eq!(b.resolve(r2, EDIT), ActSet::of(&[Act::Fire]));
        let w = Btn::Pad(PadBtn::West); assert_eq!(b.resolve(w, FIGHT), ActSet::of(&[Act::Reload])); assert_eq!(b.resolve(w, NEAR), ActSet::of(&[Act::Use])); assert_eq!(b.resolve(w, BUILD), ActSet::of(&[Act::Rotate])); assert!(b.varies(w) && !b.varies(k("Mouse1")));
    }
    #[test] fn conflicts_are_found_and_explained() {
        let b = Bindings::default(); let c = b.check(Act::Jump, 0, k("KeyG"), L); assert_eq!(c.conflicts, [Act::Edit]); assert_eq!(c.message.unwrap(), "G is already Edit piece. Both would happen while fighting, building and editing.");
        // Aim and fire on one button is a real clash, not a silent take-over.
        assert_eq!(b.check(Act::Ads, 0, k("Mouse1"), L).conflicts, [Act::Fire]);
        // Building-only actions may share: a note, no conflict.
        let c = b.check(Act::Rotate, 0, k("Space"), L); assert!(c.conflicts.is_empty()); assert_eq!(c.message.unwrap(), "While building, Space will be Rotate piece instead of Jump.");
        assert_eq!(b.check(Act::Reload, 1, k("KeyE"), L), Check::default(), "pick up and reload may share");
        assert!(b.check(Act::Jump, 0, k("Escape"), L).refused && b.check(Act::Forward, 0, Btn::Pad(PadBtn::Up), L).refused);
        let mut b = b; b.assign(Act::Jump, 0, k("KeyG"), Resolve::Both, L).unwrap(); let c = b.conflicts(); assert_eq!(c.len(), 1); assert_eq!(c[0].message(L), "G does both Jump and Edit piece while fighting, building and editing.");
    }
    #[test] fn assign_swap_take_clear_reset() {
        let mut b = Bindings::default(); b.assign(Act::Jump, 0, k("KeyG"), Resolve::Swap, L).unwrap(); assert_eq!(b.slots(Act::Jump, Keys), [Some(k("KeyG")), None]); assert_eq!(b.slots(Act::Edit, Keys), [Some(k("Space")), None]); assert!(b.conflicts().is_empty());
        b.assign(Act::Crouch, 0, k("KeyG"), Resolve::Take, L).unwrap(); assert_eq!(b.slots(Act::Jump, Keys), [None, None]); assert_eq!(b.unbound(Keys), [Act::Jump]);
        b.assign(Act::Crouch, 0, k("KeyC"), Resolve::Take, L).unwrap(); assert_eq!(b.slots(Act::Crouch, Keys), [Some(k("KeyC")), Some(k("KeyG"))], "moving between own slots never duplicates");
        b.clear(Act::Crouch, Keys, 0).unwrap(); assert_eq!(b.slots(Act::Crouch, Keys), [Some(k("KeyG")), None]); assert!(b.clear(Act::Menu, Keys, 0).is_err() && b.clear(Act::MenuAccept, Pad, 0).is_err());
        assert!(!b.is_default(Act::Crouch, Keys)); b.reset(Act::Crouch, Keys); assert!(b.is_default(Act::Crouch, Keys)); b.assign(Act::Jump, 0, Btn::Pad(PadBtn::R3), Resolve::Take, L).unwrap(); b.reset_all(Keys); assert!(b.unbound(Keys).is_empty() && !b.is_default(Act::Jump, Pad)); b.reset_all(Pad); assert_eq!(b, Bindings::default());
        b.set(Act::Menu, Keys, &[]); b.repair(); assert_eq!(b, Bindings::default());
        // Taking a menu button from an essential action is refused, and nothing changes.
        let was = b.clone(); assert!(b.assign(Act::MenuAlt, 0, Btn::Pad(PadBtn::South), Resolve::Take, L).is_err()); assert_eq!(b, was);
    }
}
