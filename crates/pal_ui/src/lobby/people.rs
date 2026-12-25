//! The right edge of the page Play: the party with its code, friends who are here, an invitation that waits.
//! Everything else about people (names, typing a code, the server's state) stands in the panel of party.rs.
use super::{heading, shortened, READ, SMALL};
use crate::draw::*;
use crate::icons::Icon;
use crate::{Cx, Ui};
use pal_core::{
    vec2, FriendState, FriendView, PartyView, SocialAct, SocialField, SocialLine, UiAction, PLACES,
};

/// Opens the panel with everything about the party.
const PANEL_ID: u32 = 8300;
const COPY_ID: u32 = 8301;
const YES_ID: u32 = 8302;
const NO_ID: u32 = 8303;
const ADD_ID: u32 = 8304;
const FRIEND_ID: u32 = 8310;

/// Widest this column gets. It never begins before `BEGINS`, a share of the screen: the figures stand there.
const WIDTH: f32 = 240.0;
const BEGINS: f32 = 0.82;
const ROW: f32 = 48.0;
/// The list ends here, as a share of the height; below it stands the chat. The panel has all friends.
const LIST_ENDS: f32 = 0.66;
const LINK: f32 = 30.0;

fn ask(cx: &mut Cx, act: SocialAct) {
    cx.act.push(UiAction::Social(act));
}

/// What can be done with a friend now.
fn offer(friend: &FriendView, party: Option<&PartyView>) -> Option<(&'static str, SocialAct)> {
    if friend.sent {
        return None;
    }
    let room = party.is_none_or(|party| party.mates.len() < PLACES && !party.playing);
    match friend.state {
        FriendState::Party(size) if party.is_none() && usize::from(size) < PLACES => {
            Some(("Join", SocialAct::Join(friend.id)))
        }
        FriendState::Here if room => Some(("Invite", SocialAct::Invite(friend.id))),
        // somebody in a full party can only be asked into one that exists
        FriendState::Party(_) if room && party.is_some() => Some(("Invite", SocialAct::Invite(friend.id))),
        _ => None,
    }
}

fn state(friend: &FriendView) -> (String, Col) {
    if friend.sent {
        return ("Invited".into(), pal::AMBER);
    }
    match friend.state {
        FriendState::Away => ("Away".into(), pal::DIM),
        FriendState::Here => ("Online".into(), pal::HEALTH),
        FriendState::Party(size) => (format!("In a party of {size}"), pal::HEALTH),
        FriendState::Match => ("In a match".into(), pal::SHIELD),
    }
}

/// Where the party and the friends stand, at the right edge of the page.
pub(super) fn column(cx: &Cx, area: R) -> R {
    let width = WIDTH.min(area.r() - cx.w * BEGINS);
    r(area.r() - width, area.y + 22.0, width, area.h)
}

impl Ui {
    pub(super) fn people(&mut self, cx: &mut Cx, area: R) {
        let social = &cx.h.social;
        if !social.on || social.open {
            return;
        }
        let column = column(cx, area);
        let mut y = self.lobby_party_head(cx, column);
        // one question at a time; an invitation goes before a request to be friends
        let question = match (&social.asked, &social.wants) {
            (Some(who), _) => Some((format!("{who} invites you"), ["Join", "Not now"], true)),
            (None, Some(who)) => Some((format!("{who} wants to be friends"), ["Yes", "No"], false)),
            (None, None) => None,
        };
        if let Some((words, answers, invites)) = question {
            let place = r(column.x, y, column.w, 88.0);
            if let Some(yes) = self.question(cx, place, &words, answers) {
                ask(cx, if invites { SocialAct::Answer(yes) } else { SocialAct::AnswerFriend(yes) });
            }
            y = place.b() + 18.0;
        }
        if !matches!(social.line, SocialLine::Ready | SocialLine::Quiet(_)) {
            if self.lobby_button(cx, PANEL_ID, r(column.x, y, column.w, 40.0), "Play with friends", false) {
                ask(cx, SocialAct::Open(true));
            }
            return;
        }
        self.friends(cx, r(column.x, y, column.w, cx.hh * LIST_ENDS - y));
    }

    /// Everybody who can be asked now, those who are away below them, and how to add somebody.
    fn friends(&mut self, cx: &mut Cx, area: R) {
        let friends = &cx.h.social.friends;
        let online = friends.iter().filter(|friend| friend.state != FriendState::Away).count();
        heading(self, cx, area.x, area.y + 18.0, 18.0, "FRIENDS");
        let words = format!("{online} online");
        let ink = if online > 0 { pal::HEALTH } else { pal::CHALK };
        cx.p.textc(T::label(17.0).right().col(ink).world(), area.r(), area.y + 10.0, &words);
        let mut y = area.y + 42.0;
        let rows = ((area.b() - y - 2.0 * LINK) / ROW).max(1.0) as usize;
        for (index, friend) in friends.iter().take(rows).enumerate() {
            self.friend(cx, FRIEND_ID + index as u32, r(area.x, y, area.w, ROW - 6.0), friend);
            y += ROW;
        }
        if friends.is_empty() {
            for line in ["Find friends by username", "while they’re online."] {
                cx.p.textc(T::ui(READ).col(pal::CHALK).world(), area.x, y + 6.0, line);
                y += 22.0;
            }
            y += 8.0;
        }
        if self.link(cx, ADD_ID, r(area.x, y, area.w, LINK - 4.0), Icon::Plus, "Add friend") {
            ask(cx, SocialAct::Open(true));
            ask(cx, SocialAct::Type(SocialField::Friend));
        }
        let more = friends.len().saturating_sub(rows);
        let words = match (more, cx.h.social.party.is_some()) {
            (0, true) => "Party and code".into(),
            (0, false) => "Manage party".into(),
            (more, _) => format!("{more} more friends"),
        };
        if self.link(cx, PANEL_ID, r(area.x, y + LINK, area.w, LINK - 4.0), Icon::ChevR, &words) {
            ask(cx, SocialAct::Open(true));
        }
    }

    /// A line that can be pressed: a sign and a few words, without a field.
    fn link(&mut self, cx: &mut Cx, id: u32, area: R, icon: Icon, words: &str) -> bool {
        let (lit, clicked) = self.hit(cx, id, area);
        let ink = mix(hex(0xD6DEEC), pal::WHITE, lit);
        let aside = if self.still { 0.0 } else { 3.0 * lit };
        cx.p.icon(icon, vec2(area.x + 7.0 + aside, area.cy()), 13.0, mix(pal::AMBER, pal::CORAL, lit));
        cx.p.textc(T::label(17.0).col(ink).world(), area.x + 22.0 + aside, area.cy(), words);
        clicked
    }

    /// The party and its code. Returns where the next part begins.
    fn lobby_party_head(&mut self, cx: &mut Cx, column: R) -> f32 {
        let Some(party) = &cx.h.social.party else { return column.y };
        heading(self, cx, column.x, column.y + 18.0, 18.0, "PARTY");
        let count = format!("{} of {PLACES}", party.mates.len());
        cx.p.textc(T::label(18.0).right().col(pal::CHALK).world(), column.r(), column.y + 10.0, &count);
        let row = r(column.x, column.y + 42.0, column.w, 46.0);
        let (top, bot) = (fade(hex(0x22335A), 0.90), fade(hex(0x141E38), 0.90));
        cx.p.shape(row, Bx { cut: 13.0, top, bot, ..Bx::S });
        let (style, code) = shortened(&cx.p, T::disp(28.0).col(pal::AMBER), &party.code, row.w - 104.0);
        cx.p.textc(style, row.x + 14.0, row.cy(), &code);
        let words = if party.copied { "Copied" } else { "Copy" };
        if self.lobby_button(cx, COPY_ID, r(row.r() - 82.0, row.y + 7.0, 74.0, 30.0), words, false) {
            ask(cx, SocialAct::Copy);
        }
        row.b() + 18.0
    }

    /// Somebody waits for an answer. None: not yet.
    fn question(&mut self, cx: &mut Cx, area: R, words: &str, answers: [&str; 2]) -> Option<bool> {
        cx.p.shadow_cut(area, 14.0, 0.34, 15.0, Cut::Tr);
        cx.p.shape(area, Bx { cut: 15.0, top: hex(0x4A3A22), bot: hex(0x2A2430), ..Bx::S });
        cx.p.rect(r(area.x, area.y, 4.0, area.h), 0.0, pal::AMBER);
        let (style, text) = shortened(&cx.p, T::label(18.0).col(pal::CHALK), words, area.w - 36.0);
        cx.p.textc(style, area.x + 16.0, area.y + 22.0, &text);
        let half = (area.w - 40.0) * 0.5;
        let button = r(area.x + 16.0, area.b() - 44.0, half, 32.0);
        let yes = self.lobby_button(cx, YES_ID, button, answers[0], true);
        let no = self.lobby_button(cx, NO_ID, button.mv(half + 10.0, 0.0), answers[1], false);
        (yes || no).then_some(yes)
    }

    fn friend(&mut self, cx: &mut Cx, id: u32, area: R, friend: &FriendView) {
        let away = friend.state == FriendState::Away && !friend.sent;
        let field = fade(hex(0x18243F), if away { 0.58 } else { 0.78 });
        cx.p.shape(area, Bx { cut: 11.0, top: field, bot: field, ..Bx::S });
        let (words, colour) = state(friend);
        cx.p.rect(r(area.x, area.y, 3.0, area.h), 0.0, colour);
        let ink = if away { pal::DIM } else { pal::CHALK };
        let room = area.w - if away { 24.0 } else { 92.0 };
        let (style, name) = shortened(&cx.p, T::label(18.0).col(ink), &friend.name, room);
        cx.p.textc(style, area.x + 12.0, area.y + 14.0, &name);
        cx.p.textc(T::ui(SMALL).col(colour), area.x + 14.0, area.y + 31.0, &words);
        match offer(friend, cx.h.social.party.as_ref()) {
            Some((words, act)) => {
                if self.lobby_button(cx, id, r(area.r() - 76.0, area.y + 6.0, 68.0, 28.0), words, false) {
                    ask(cx, act);
                }
            }
            None if friend.sent => cx.p.icon(Icon::Check, vec2(area.r() - 24.0, area.cy()), 15.0, pal::AMBER),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn friend(state: FriendState) -> FriendView {
        FriendView { id: 7, name: "Marlow".into(), state, sent: false }
    }

    #[test]
    fn a_friend_in_a_party_is_joined_and_one_alone_is_invited() {
        assert_eq!(offer(&friend(FriendState::Party(2)), None), Some(("Join", SocialAct::Join(7))));
        assert_eq!(offer(&friend(FriendState::Here), None), Some(("Invite", SocialAct::Invite(7))));
        assert_eq!(offer(&friend(FriendState::Match), None), None);
        assert_eq!(offer(&friend(FriendState::Party(4)), None), None);
    }

    #[test]
    fn nobody_is_invited_twice_or_into_a_full_party() {
        assert_eq!(offer(&FriendView { sent: true, ..friend(FriendState::Here) }, None), None);
        let full = PartyView { mates: vec![Default::default(); PLACES], ..Default::default() };
        assert_eq!(offer(&friend(FriendState::Here), Some(&full)), None);
    }
}
