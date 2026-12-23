//! Physical buttons: names for files, readable names for people, glyphs for prompts.
use crate::Act;

/// A keyboard key by position. File names are winit's `KeyCode` names (`KeyW`, `ShiftLeft`), so old settings files stay valid.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key(u8);
/// (file name, readable name, short label for on-screen prompts)
const KEYS: &[(&str, &str, &str)] = &[
    ("KeyA", "A", "A"), ("KeyB", "B", "B"), ("KeyC", "C", "C"), ("KeyD", "D", "D"), ("KeyE", "E", "E"), ("KeyF", "F", "F"), ("KeyG", "G", "G"), ("KeyH", "H", "H"), ("KeyI", "I", "I"), ("KeyJ", "J", "J"), ("KeyK", "K", "K"), ("KeyL", "L", "L"), ("KeyM", "M", "M"),
    ("KeyN", "N", "N"), ("KeyO", "O", "O"), ("KeyP", "P", "P"), ("KeyQ", "Q", "Q"), ("KeyR", "R", "R"), ("KeyS", "S", "S"), ("KeyT", "T", "T"), ("KeyU", "U", "U"), ("KeyV", "V", "V"), ("KeyW", "W", "W"), ("KeyX", "X", "X"), ("KeyY", "Y", "Y"), ("KeyZ", "Z", "Z"),
    ("Digit0", "0", "0"), ("Digit1", "1", "1"), ("Digit2", "2", "2"), ("Digit3", "3", "3"), ("Digit4", "4", "4"), ("Digit5", "5", "5"), ("Digit6", "6", "6"), ("Digit7", "7", "7"), ("Digit8", "8", "8"), ("Digit9", "9", "9"),
    ("Space", "Space", "SPACE"), ("Tab", "Tab", "TAB"), ("Escape", "Esc", "ESC"), ("Enter", "Return", "RETURN"), ("Backspace", "Delete", "DEL"), ("Backquote", "Backtick", "`"), ("Minus", "Minus", "-"), ("Equal", "Equals", "="), ("BracketLeft", "Left Bracket", "["), ("BracketRight", "Right Bracket", "]"),
    ("Backslash", "Backslash", "\\"), ("Semicolon", "Semicolon", ";"), ("Quote", "Quote", "'"), ("Comma", "Comma", ","), ("Period", "Full Stop", "."), ("Slash", "Slash", "/"), ("IntlBackslash", "Section", "§"), ("CapsLock", "Caps Lock", "CAPS"),
    ("ShiftLeft", "Left Shift", "SHIFT"), ("ShiftRight", "Right Shift", "R SHIFT"), ("ControlLeft", "Left Control", "CTRL"), ("ControlRight", "Right Control", "R CTRL"), ("AltLeft", "Left Option", "OPT"), ("AltRight", "Right Option", "R OPT"), ("SuperLeft", "Left Command", "CMD"), ("SuperRight", "Right Command", "R CMD"),
    ("ArrowUp", "Up Arrow", "UP"), ("ArrowDown", "Down Arrow", "DOWN"), ("ArrowLeft", "Left Arrow", "LEFT"), ("ArrowRight", "Right Arrow", "RIGHT"), ("Home", "Home", "HOME"), ("End", "End", "END"), ("PageUp", "Page Up", "PG UP"), ("PageDown", "Page Down", "PG DN"), ("Delete", "Forward Delete", "FWD DEL"),
    ("F1", "F1", "F1"), ("F2", "F2", "F2"), ("F3", "F3", "F3"), ("F4", "F4", "F4"), ("F5", "F5", "F5"), ("F6", "F6", "F6"), ("F7", "F7", "F7"), ("F8", "F8", "F8"), ("F9", "F9", "F9"), ("F10", "F10", "F10"), ("F11", "F11", "F11"), ("F12", "F12", "F12"),
    ("Numpad0", "Keypad 0", "KP 0"), ("Numpad1", "Keypad 1", "KP 1"), ("Numpad2", "Keypad 2", "KP 2"), ("Numpad3", "Keypad 3", "KP 3"), ("Numpad4", "Keypad 4", "KP 4"), ("Numpad5", "Keypad 5", "KP 5"), ("Numpad6", "Keypad 6", "KP 6"), ("Numpad7", "Keypad 7", "KP 7"), ("Numpad8", "Keypad 8", "KP 8"), ("Numpad9", "Keypad 9", "KP 9"),
    ("NumpadAdd", "Keypad Plus", "KP +"), ("NumpadSubtract", "Keypad Minus", "KP -"), ("NumpadMultiply", "Keypad Times", "KP *"), ("NumpadDivide", "Keypad Divide", "KP /"), ("NumpadDecimal", "Keypad Point", "KP ."), ("NumpadEnter", "Keypad Enter", "KP RET"),
];
impl Key {
    /// From a winit `KeyCode` debug name: `Key::parse(&format!("{code:?}"))`. None = a key the game does not offer for binding.
    pub fn parse(s: &str) -> Option<Key> { KEYS.iter().position(|k| k.0 == s).map(|i| Key(i as u8)) }
    pub fn all() -> impl Iterator<Item = Key> { (0..KEYS.len() as u8).map(Key) }
    fn row(self) -> (&'static str, &'static str, &'static str) { KEYS.get(self.0 as usize).copied().unwrap_or(("?", "?", "?")) }
    pub fn name(self) -> &'static str { self.row().0 }
    pub fn readable(self) -> &'static str { self.row().1 }
    pub fn label(self) -> &'static str { self.row().2 }
}
impl std::fmt::Debug for Key { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.name()) } }

/// Controller buttons by position, never by printed letter.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum PadBtn { South, East, West, North, L1, R1, L2, R2, L3, R3, Up, Down, Left, Right, Menu, View, Share, Touchpad, Paddle1, Paddle2, Paddle3, Paddle4 }
pub const PAD_BTNS: usize = PadBtn::Paddle4 as usize + 1;
impl PadBtn {
    pub const ALL: [PadBtn; PAD_BTNS] = { use PadBtn::*; [South, East, West, North, L1, R1, L2, R2, L3, R3, Up, Down, Left, Right, Menu, View, Share, Touchpad, Paddle1, Paddle2, Paddle3, Paddle4] };
    pub fn is_trigger(self) -> bool { matches!(self, PadBtn::L2 | PadBtn::R2) }
}

/// Which printed names a controller carries.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Family { /// letters A B X Y, bumpers LB RB, triggers LT RT
    #[default] Letters, /// cross, circle, square, triangle, L1 R1 L2 R2
    Shapes, /// letters with A on the right and X on top, L R ZL ZR
    Mirrored }
impl Family {
    /// From GameController's product category and vendor name.
    pub fn detect(category: &str, vendor: &str) -> Family {
        let s = format!("{category} {vendor}").to_lowercase(); let has = |k: &[&str]| k.iter().any(|k| s.contains(k));
        if has(&["dualsense", "dualshock", "playstation"]) { Family::Shapes } else if has(&["switch", "joy-con", "joycon", "nintendo"]) { Family::Mirrored } else { Family::Letters }
    }
}
/// What to draw inside a prompt.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shape { Key, MouseLeft, MouseRight, MouseMiddle, MouseSide, WheelUp, WheelDown, /// round face button with `text` in it
    Letter, Cross, Circle, Square, Triangle, Bumper, Trigger, StickClick, DpadUp, DpadDown, DpadLeft, DpadRight, /// three lines
    Menu, /// the small button left of the middle
    View, Share, Touchpad, Paddle }
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Glyph { pub shape: Shape, /// printed on the button; empty when the shape says it all
    pub text: String }

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Btn { Key(Key), /// 1 left, 2 right, 3 middle, 4 back, 5 forward
    Mouse(u8), WheelUp, WheelDown, Pad(PadBtn), /// pressed by automation, not by a device
    Script(Act) }
impl Btn {
    /// Shorthand for tests and defaults: `Btn::key("KeyW")`.
    pub fn key(s: &str) -> Option<Btn> { Key::parse(s).map(Btn::Key) }
    pub fn is_pad(self) -> bool { matches!(self, Btn::Pad(_)) }
    /// Name in the settings file.
    pub fn name(self) -> String { match self { Btn::Key(k) => k.name().into(), Btn::Mouse(n) => format!("Mouse{n}"), Btn::Pad(p) => format!("{p:?}"), Btn::Script(a) => format!("{a:?}"), b => format!("{b:?}") } }
    /// Keyboard and mouse names.
    pub fn parse(s: &str) -> Option<Btn> {
        match s { "WheelUp" => return Some(Btn::WheelUp), "WheelDown" => return Some(Btn::WheelDown), _ => {} }
        if let Some(n) = s.strip_prefix("Mouse") { return n.parse().ok().filter(|n| (1..=32).contains(n)).map(Btn::Mouse) }
        Btn::key(s)
    }
    pub fn parse_pad(s: &str) -> Option<Btn> { PadBtn::ALL.into_iter().find(|p| format!("{p:?}") == s).map(Btn::Pad) }
    /// Full name for lists and messages.
    pub fn readable(self, f: Family) -> String {
        match self {
            Btn::Key(k) => k.readable().into(), Btn::Mouse(1) => "Left Mouse".into(), Btn::Mouse(2) => "Right Mouse".into(), Btn::Mouse(3) => "Middle Mouse".into(), Btn::Mouse(4) => "Mouse Back".into(), Btn::Mouse(5) => "Mouse Forward".into(), Btn::Mouse(n) => format!("Mouse {n}"),
            Btn::WheelUp => "Wheel Up".into(), Btn::WheelDown => "Wheel Down".into(), Btn::Script(a) => format!("script {a:?}"),
            Btn::Pad(p) => match (p, self.glyph(f)) {
                (_, Glyph { shape: Shape::Cross, .. }) => "Cross".into(), (_, Glyph { shape: Shape::Circle, .. }) => "Circle".into(), (_, Glyph { shape: Shape::Square, .. }) => "Square".into(), (_, Glyph { shape: Shape::Triangle, .. }) => "Triangle".into(),
                (PadBtn::Up, _) => "D-pad Up".into(), (PadBtn::Down, _) => "D-pad Down".into(), (PadBtn::Left, _) => "D-pad Left".into(), (PadBtn::Right, _) => "D-pad Right".into(), (PadBtn::L3, _) => "Left Stick Click".into(), (PadBtn::R3, _) => "Right Stick Click".into(),
                (PadBtn::Menu, _) => match f { Family::Letters => "Menu", Family::Shapes => "Options", Family::Mirrored => "Plus" }.into(), (PadBtn::View, _) => match f { Family::Letters => "View", Family::Shapes => "Create", Family::Mirrored => "Minus" }.into(),
                (PadBtn::Share, _) => "Share".into(), (PadBtn::Touchpad, _) => "Touchpad".into(), (_, g) => g.text,
            },
        }
    }
    /// Short label for prompts drawn as text.
    pub fn label(self) -> String { self.label_on(Family::Letters) }
    pub fn label_on(self, f: Family) -> String {
        match self { Btn::Key(k) => k.label().into(), Btn::Mouse(1) => "LMB".into(), Btn::Mouse(2) => "RMB".into(), Btn::Mouse(3) => "MMB".into(), Btn::Mouse(n) => format!("M{n}"), Btn::WheelUp => "WHEEL+".into(), Btn::WheelDown => "WHEEL-".into(), Btn::Script(_) => "--".into(), b => b.readable(f).to_uppercase() }
    }
    pub fn glyph(self, f: Family) -> Glyph {
        let g = |shape, t: &str| Glyph { shape, text: t.into() };
        let pick = |a: &'static str, b: &'static str, c: &'static str| match f { Family::Letters => a, Family::Shapes => b, Family::Mirrored => c };
        let face = |l: &'static str, s: Shape, m: &'static str| match f { Family::Letters => g(Shape::Letter, l), Family::Shapes => g(s, ""), Family::Mirrored => g(Shape::Letter, m) };
        use PadBtn as P;
        match self {
            Btn::Mouse(1) => g(Shape::MouseLeft, ""), Btn::Mouse(2) => g(Shape::MouseRight, ""), Btn::Mouse(3) => g(Shape::MouseMiddle, ""), Btn::Mouse(n) => g(Shape::MouseSide, &n.to_string()), Btn::WheelUp => g(Shape::WheelUp, ""), Btn::WheelDown => g(Shape::WheelDown, ""),
            Btn::Key(k) => g(Shape::Key, k.label()), Btn::Script(_) => g(Shape::Key, "--"),
            Btn::Pad(p) => match p {
                P::South => face("A", Shape::Cross, "B"), P::East => face("B", Shape::Circle, "A"), P::West => face("X", Shape::Square, "Y"), P::North => face("Y", Shape::Triangle, "X"),
                P::L1 => g(Shape::Bumper, pick("LB", "L1", "L")), P::R1 => g(Shape::Bumper, pick("RB", "R1", "R")), P::L2 => g(Shape::Trigger, pick("LT", "L2", "ZL")), P::R2 => g(Shape::Trigger, pick("RT", "R2", "ZR")),
                P::L3 => g(Shape::StickClick, pick("LS", "L3", "LS")), P::R3 => g(Shape::StickClick, pick("RS", "R3", "RS")),
                P::Up => g(Shape::DpadUp, ""), P::Down => g(Shape::DpadDown, ""), P::Left => g(Shape::DpadLeft, ""), P::Right => g(Shape::DpadRight, ""),
                P::Menu => g(Shape::Menu, ""), P::View => g(Shape::View, ""), P::Share => g(Shape::Share, ""), P::Touchpad => g(Shape::Touchpad, ""),
                P::Paddle1 => g(Shape::Paddle, "P1"), P::Paddle2 => g(Shape::Paddle, "P2"), P::Paddle3 => g(Shape::Paddle, "P3"), P::Paddle4 => g(Shape::Paddle, "P4"),
            },
        }
    }
}
#[cfg(test)]
mod t { use super::*;
    #[test] fn names_are_unique_and_round_trip() {
        for k in Key::all() { assert_eq!(Btn::parse(k.name()), Some(Btn::Key(k))); assert!(Key::all().all(|o| o == k || (o.name() != k.name() && o.readable() != k.readable() && o.label() != k.label())), "{k:?}") }
        for p in PadBtn::ALL { let b = Btn::Pad(p); assert_eq!(Btn::parse_pad(&b.name()), Some(b)); for f in [Family::Letters, Family::Shapes, Family::Mirrored] { let n = b.readable(f); assert!(!n.is_empty()); assert!(PadBtn::ALL.iter().all(|o| *o == p || Btn::Pad(*o).readable(f) != n), "{n}") } }
        assert_eq!(Btn::parse("Mouse0"), None); assert_eq!(Btn::parse("Mouse999"), None); assert_eq!(Btn::parse("KeyÄ"), None);
    }
    #[test] fn families() {
        assert_eq!(Family::detect("DualSense", "Sony"), Family::Shapes); assert_eq!(Family::detect("DualShock 4", ""), Family::Shapes); assert_eq!(Family::detect("Xbox One", "Xbox Wireless Controller"), Family::Letters); assert_eq!(Family::detect("Switch Pro Controller", ""), Family::Mirrored); assert_eq!(Family::detect("MFi", "Other"), Family::Letters);
        assert_eq!(Btn::Pad(PadBtn::South).glyph(Family::Shapes).shape, Shape::Cross); assert_eq!(Btn::Pad(PadBtn::South).glyph(Family::Mirrored).text, "B");
    }
}
