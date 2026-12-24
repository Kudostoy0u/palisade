//! Party and friends as the app hands them to the interface, and what the player asks for. The interface knows nothing about servers: everything here is already text or a plain state.
//! Owner: Online (filled by pal_app from pal_net, drawn by pal_ui/party.rs).

/// Most people in a party.
pub const PARTY_MAX: usize = 4;
/// Signs in an invitation code.
pub const CODE_LEN: usize = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocialView { /// false: this build has no online play, nothing is drawn
    pub on: bool, /// the panel is open
    pub open: bool, /// the player's own name
    pub name: String, pub line: SocialLine, pub party: Option<PartyView>, /// without those who are in the player's own party; whoever is here comes first
    pub friends: Vec<FriendView>, /// a field that is being typed in, with what stands in it
    pub typing: Option<(SocialField, String)>, /// a sentence for the player, e.g. why something was refused; true = it went wrong
    pub note: Option<(String, bool)>, /// somebody invites the player: his name
    pub asked: Option<String>, /// somebody wants to be friends: his name
    pub wants: Option<String> }
/// The way to the server.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SocialLine { /// not asked for yet
    #[default] Idle, /// the server is starting: seconds so far, seconds it usually takes
    Waking(f32, f32), Ready, /// no word from it for so many seconds
    Quiet(f32), /// cannot be reached
    Down, /// this player has no invitation yet
    Uninvited, /// played enough for now: hours until the server may start again, 0 = not known
    Closed(u32) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialField { Code, Name, /// a line to the party; it can be written while the panel is closed
    Chat, /// name and code of somebody who is to become a friend: `Marlow 7KD-WQ3`
    Friend }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyView { /// as shown, with its dash
    pub code: String, /// 0 solo, 1 duo, 2 trio, 3 squad
    pub mode: u8, /// a match with building
    pub build: bool, pub leader: u8, pub you: u8, pub playing: bool, pub mates: Vec<MateView>, /// the code was just copied
    pub copied: bool, /// what has been written since the player came into the party, the oldest first; without the ones he does not want to read
    pub chat: Vec<ChatLine> }
/// One line in the chat of the party.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatLine { /// goes up; 0 = still on its way
    pub id: u32, /// stands for the writer, see `SocialAct::Mute`
    pub from: u32, pub name: String, pub text: String, /// written by the player
    pub own: bool, /// the server has it; false only for the player's own
    pub sent: bool }
/// Longest line in letters.
pub const CHAT_LETTERS: usize = 120;
/// Ready lines for those without a keyboard, sent with `SocialAct::Phrase`.
pub const CHAT_PHRASES: [&str; 8] = [
    "Ready when you are.",
    "One minute.",
    "Where do we land?",
    "You lead.",
    "Another one?",
    "I need a break.",
    "Well played.",
    "Good night, all.",
];
/// Longest name and code together.
pub const CARD_LETTERS: usize = 24;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MateView { pub name: String, pub ready: bool, /// false: connection lost, the place is kept for a while
    pub here: bool, /// already in the list of friends
    pub friend: bool, pub outfit: u8, /// 0 = not known
    pub level: u16 }
#[derive(Clone, Debug, PartialEq)]
pub struct FriendView { pub id: u16, pub name: String, pub state: FriendState, /// an invitation is on its way
    pub sent: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FriendState { #[default] Away, /// in the menu
    Here, /// in a party with so many people
    Party(u8), Match }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialAct { /// open or close the panel
    Open(bool), /// a party of one's own
    Start, Type(SocialField), /// take what was typed
    Enter, /// leave the field
    Cancel, /// name and code to the clipboard, as `SocialField::Friend` takes them
    Copy, Mode(u8), Ready(bool), Leave, /// send the one in this place away
    Kick(u8), /// ask the one in this place to be friends
    Befriend(u8), Invite(u16), Join(u16), Forget(u16), /// answer to `asked`
    Answer(bool), /// try the server again
    Again, /// a match with building, or without
    Build(bool), /// take an invitation from the clipboard
    Invitation, /// do not show lines of this writer (`ChatLine::from`) any more; once again takes it back. Lasts until the game is closed
    Mute(u32), /// say one of `CHAT_PHRASES`; what stands in the field stays there
    Phrase(u8), /// answer to `wants`
    AnswerFriend(bool) }
