//! The chat over the photo mode (issue #5461): answering the people one
//! photographs without losing the shot. Aurora's own, as the viewfinder is:
//! in the Second Life viewer, Firestorm and Alchemy the snapshot window is a
//! window beside the others, and the chat stays usable next to it.
//!
//! As for the inventory (app/photo_inventory.rs), the photo mode opens with a
//! clear view whatever was open. The chat shown over it has flags of its own
//! (`PhotoChat`), never saved: `Panels::chat` keeps what it was. It is more
//! than one window, though: the conversations and the Contacts in windows of
//! their own show and go with Conversations. One the user keeps outside the
//! viewer covers nothing of the picture: it stays live.
//!
//! The chat is never in a photo: one taken from the viewfinder carries no
//! interface (`photo_inventory::photo_interface`).

use super::*;
use crate::slapp::{AgentVerb, AppLink};
use crate::ui::context::CtxAction;
use crate::ui::widgets::{PhotoOwner, PhotoWindows};

/// The Conversations window.
const WINDOW: &str = "conversations";

/// The chat asked for over the picture.
#[derive(Default)]
pub(super) struct PhotoChat {
    /// Its windows show over the picture.
    over: bool,
    /// Conversations is one of them: closed, those of their own stay.
    main: bool,
    /// Conversations was live outside the viewer's last frame.
    main_outside: bool,
    /// Escape just closed it (`keeps_full_frame`).
    escaped: bool,
    /// The photo mode was on last frame.
    inside: bool,
    /// Its windows were drawn last frame.
    drawn: bool,
}

/// What decides whether the photo mode shows it.
#[derive(Clone, Copy, Default)]
pub(super) struct Facts {
    /// Conversations was open before the photo mode (`Panels::chat`).
    pub panel: bool,
    /// Conversations is outside the viewer's.
    pub outside: bool,
    /// A conversation's own window, or the Contacts', is open outside.
    pub own_outside: bool,
    /// The outfit's square photo mode: it has none of the dock's tools.
    pub outfit: bool,
}

impl Facts {
    /// Conversations is live outside: the button and the shortcuts are its.
    fn main_outside(self) -> bool {
        self.panel && self.outside
    }
}

impl PhotoChat {
    /// How its windows are drawn this frame, None: not at all.
    pub fn shown(&self, facts: Facts) -> Option<PhotoWindows> {
        if facts.outfit {
            None
        } else if self.over {
            Some(PhotoWindows::Raised)
        } else if facts.main_outside() || facts.own_outside {
            Some(PhotoWindows::OutsideOnly)
        } else {
            None
        }
    }

    /// The dock's button is lit.
    pub fn lit(&self, facts: Facts) -> bool {
        !facts.outfit && (self.over || facts.main_outside())
    }

    /// Conversations is open, as the photo mode shows it.
    pub fn main_open(&self, facts: Facts) -> bool {
        facts.main_outside() || (self.over && self.main)
    }

    /// Conversations opened or closed over the picture, by itself, by a
    /// conversation asked for, or by a window attached back to it.
    fn set_main(&mut self, open: bool) {
        self.main = open;
        self.over |= open;
    }

    /// After its windows: the last one closed, the chat is. `own_inside`:
    /// one of a conversation or of the Contacts is open in the viewer's.
    fn settle(&mut self, own_inside: bool) {
        self.over &= self.main || own_inside;
    }

    fn close(&mut self) {
        self.over = false;
        self.main = false;
    }

    /// Every frame: the photo mode over (closed, another look chosen in
    /// Preferences, a logout…) ends it. Conversations brought back inside
    /// from another screen meanwhile shows over the picture. True once, as
    /// the photo mode ends.
    pub fn follow(&mut self, full_frame: bool, facts: Facts) -> bool {
        let ended = std::mem::replace(&mut self.inside, full_frame) && !full_frame;
        let outside = full_frame && facts.main_outside();
        let brought_back = self.main_outside && facts.panel && !facts.outside;
        self.main_outside = outside;
        self.drawn &= full_frame;
        if !full_frame || facts.outfit {
            self.close();
        } else if outside {
            // (taken out from over the picture: `Panels::chat` is its flag
            // again, and closes it)
            self.main = false;
        } else if brought_back {
            self.set_main(true);
        }
        ended
    }

    /// Whether its windows are `drawn` this frame: true once as they leave.
    fn leaves(&mut self, drawn: bool) -> bool {
        std::mem::replace(&mut self.drawn, drawn) && !drawn
    }

    /// Escape closes it before it leaves the photo mode: true when it did.
    pub fn escape(&mut self) -> bool {
        let closed = self.over;
        self.close();
        self.escaped |= closed;
        closed
    }

    /// The panel look's full-frame view reads Escape itself, on the frame
    /// after: not the press that closed the chat, nor while it is open
    /// (typed in its field). Asked once a frame.
    pub fn keeps_full_frame(&mut self) -> bool {
        std::mem::take(&mut self.escaped) || self.over
    }
}

/// A choice of a menu opens a window the photo mode does not draw: it waits
/// behind, and nothing would show for the click. (A link, a place shown and
/// Inspect say it themselves: `App::on_ctx_action`.)
pub(super) fn menu_waits_behind(action: &CtxAction) -> bool {
    matches!(
        action,
        CtxAction::Profile(_)
            | CtxAction::RosterProfile(_)
            | CtxAction::ObjectProfile(_)
            | CtxAction::InspectAvatar(_)
            | CtxAction::ReportAbuse(_)
            | CtxAction::InviteToGroup(_)
            | CtxAction::GroupChatEject { .. }
            | CtxAction::GroupChatBan { .. }
            | CtxAction::BanFromAllGroups { .. }
            | CtxAction::PayResident(_)
            | CtxAction::OpenPeople(_)
            | CtxAction::ShowOnMap(_)
            | CtxAction::ShowPlaceOnMap { .. }
            | CtxAction::CustomizeMenu(_)
    )
}

/// What a viewer link opens waits behind the photo mode. A conversation opens
/// over the picture, but in the outfit's square photo, and the Contacts'
/// questions show with the chat (`chat`: it is drawn).
fn link_waits_behind(link: &AppLink, outfit: bool, chat: bool) -> bool {
    match link {
        AppLink::Agent { verb: AgentVerb::Im, .. } => outfit,
        AppLink::Agent {
            verb: AgentVerb::OfferTeleport | AgentVerb::RequestFriend | AgentVerb::RemoveFriend,
            ..
        } => !chat,
        _ => link.opens_window(),
    }
}

/// As `menu_waits_behind`, for a button of Contacts.
pub(super) fn contacts_wait_behind(action: &ui::contacts::ContactsAction) -> bool {
    use ui::contacts::ContactsAction as Contacts;
    matches!(
        action,
        Contacts::Profile(_) | Contacts::RosterProfile(_) | Contacts::GroupTitles | Contacts::SearchGroups | Contacts::GroupInvite(_)
    )
}

/// As `menu_waits_behind`, for a row of Conversations › Contacts.
fn people_wait_behind(action: &ui::people::PeopleAction) -> bool {
    use ui::people::PeopleAction as People;
    match action {
        People::Profile(_) | People::RosterProfile(_) | People::ConversationLog | People::SearchGroups | People::InviteToGroup(_) => true,
        People::Contacts(action) => contacts_wait_behind(action),
        _ => false,
    }
}

impl App {
    pub(super) fn photo_chat_facts(&self) -> Facts {
        let ctx = &self.egui_ctx;
        Facts {
            panel: self.panels.chat,
            outside: crate::outside::native(ctx, egui::Id::unique(WINDOW)),
            own_outside: self.chat_ui.own_window_shown(ctx, true) || self.torn_contacts_shown(true),
            outfit: self.outfit_photo_mode(),
        }
    }

    /// The Contacts' own window is open, outside the viewer's or inside.
    fn torn_contacts_shown(&self, outside: bool) -> bool {
        self.settings.contacts.torn_off
            && self.panels.contacts
            && crate::outside::native(&self.egui_ctx, egui::Id::unique(ui::contacts::WINDOW)) == outside
    }

    /// Conversations is open in the frame drawn now: the photo mode's own
    /// flag over it, unless its window is outside the viewer's.
    pub(super) fn conversations_open(&self) -> bool {
        let facts = self.photo_chat_facts();
        if self.photo_full_frame() && !facts.outfit {
            self.snapshots.chat_over.main_open(facts)
        } else {
            self.panels.chat
        }
    }

    pub(super) fn set_conversations_open(&mut self, open: bool) {
        let facts = self.photo_chat_facts();
        if self.photo_full_frame() && !facts.outfit && !facts.main_outside() {
            if open && !self.snapshots.chat_over.over {
                self.chat_ui.opens_over_photo();
            }
            self.snapshots.chat_over.set_main(open);
        } else {
            self.panels.chat = open;
        }
    }

    /// The chat's windows drawn in this frame, and whether Conversations is
    /// one of them (`ui::chat::conversations_in_sight`).
    pub(super) fn chat_drawn(&self) -> (bool, ui::chat::Drawn) {
        use ui::chat::Drawn;
        if !self.photo_full_frame() || self.interface.ui_off || self.director_playing() {
            let drawn = if self.windows_drawn() { Drawn::All } else { Drawn::None };
            return (self.panels.chat, drawn);
        }
        let facts = self.photo_chat_facts();
        let drawn = match self.snapshots.chat_over.shown(facts) {
            None => Drawn::None,
            Some(PhotoWindows::OutsideOnly) => Drawn::Outside,
            Some(_) => Drawn::All,
        };
        (self.snapshots.chat_over.main_open(facts), drawn)
    }

    /// Each frame, with the photo mode on or not.
    pub(super) fn photo_chat_follow(&mut self, full_frame: bool) {
        let facts = self.photo_chat_facts();
        if self.snapshots.chat_over.follow(full_frame, facts) {
            self.chat_ui.back_from_photo(self.panels.chat);
            // (typed in as the photo mode ended)
            self.egui_ctx.memory_mut(|m| m.stop_text_input());
        }
    }

    /// The dock's button and the Conversations shortcut, the photo mode being
    /// open. They show all its windows or none; minimized, Conversations
    /// expands. Outside the viewer's, it is theirs as usual.
    pub(super) fn photo_chat_toggle(&mut self) {
        let facts = self.photo_chat_facts();
        if facts.outfit {
            return;
        }
        let ctx = self.egui_ctx.clone();
        let chat = &mut self.snapshots.chat_over;
        if chat.over && !chat.main {
            self.photo_chat_close();
        } else if !chat.over && facts.main_outside() {
            ui::widgets::toggle_floater(&ctx, WINDOW, &mut self.panels.chat);
        } else {
            let mut main = chat.main;
            ui::widgets::toggle_floater(&ctx, WINDOW, &mut main);
            if main {
                self.photo_shutter_let_go();
                self.set_conversations_open(true);
            } else {
                self.photo_chat_close();
            }
        }
    }

    /// The Nearby Chat shortcut: as outside the photo mode, its window or its
    /// tab, over the picture.
    pub(super) fn photo_nearby_chat(&mut self) {
        let facts = self.photo_chat_facts();
        if facts.outfit {
            return;
        }
        let ctx = self.egui_ctx.clone();
        let hidden = self.snapshots.chat_over.shown(facts).is_none();
        let mut main = self.conversations_open();
        if hidden && self.chat_ui.nearby_apart() {
            // (open before the photo mode and out of sight: shown, not closed)
            self.chat_ui.nearby_to_type(&ctx);
        } else {
            self.chat_ui.toggle_nearby_chat(&ctx, &mut main);
        }
        self.photo_shutter_let_go();
        self.set_conversations_open(main);
        let own = self.chat_ui.own_window_shown(&ctx, false) || self.torn_contacts_shown(false);
        let chat = &mut self.snapshots.chat_over;
        chat.over |= own;
        chat.settle(own);
    }

    /// Enter in the panel look's full-frame view (the viewfinder's is its
    /// shutter): the chat, its field ready to type in.
    pub(super) fn photo_chat_type(&mut self) {
        if !self.conversations_open() {
            self.photo_chat_toggle();
        }
        self.chat_ui.field_wants_keyboard();
    }

    fn photo_chat_close(&mut self) {
        self.snapshots.chat_over.close();
        // the viewfinder has its keys again
        self.chat_ui.let_keyboard_go();
        self.egui_ctx.memory_mut(|m| m.stop_text_input());
    }

    /// Escape, before the photo mode's own: true when it closed the chat.
    /// (Typed in the field, it is the field's: this is not asked.)
    pub(super) fn photo_chat_escape(&mut self) -> bool {
        let closed = self.snapshots.chat_over.escape();
        if closed {
            self.photo_chat_close();
        }
        closed
    }

    /// Enter held as the chat takes the keyboard: its release will not reach
    /// the viewfinder, whose next press must focus again.
    fn photo_shutter_let_go(&mut self) {
        self.snapshots.vf.pressed = false;
    }

    /// The photo mode's frame: the chat over the picture, or its windows
    /// outside the viewer's.
    pub(super) fn chat_over_photo(
        &mut self,
        ctx: &egui::Context,
        p: &crate::theme::Palette,
        voice_levels: &std::collections::HashMap<uuid::Uuid, (f32, bool)>,
        a: &mut UiActions,
    ) {
        let shown = self.snapshots.chat_over.shown(self.photo_chat_facts());
        if self.snapshots.chat_over.leaves(shown.is_some()) {
            self.chat_ui.previews.stop_card_video();
        }
        let Some(how) = shown else {
            // (a line left unsent: we no longer "type")
            for (to, typing) in self.chat_ui.typing_notices() {
                a.typing.push(self.typing_notice(to, typing));
            }
            return;
        };
        self.photo_windows_room(ctx);
        ui::widgets::set_photo_windows(ctx, PhotoOwner::Chat, how);
        let people = self.conversation_windows(ctx, p, voice_levels, a);
        for action in people {
            if people_wait_behind(&action) {
                self.photo_window_waits();
            }
            self.on_people_action(ctx, action, a);
        }
        ui::widgets::set_photo_windows(ctx, PhotoOwner::Chat, PhotoWindows::Ordinary);
        self.close_all_question(ctx, p);
        let own = self.chat_ui.own_window_shown(ctx, false) || self.torn_contacts_shown(false);
        self.snapshots.chat_over.settle(own);
        // what its cards offer is seen there, as in the ordinary frame
        let (main, drawn) = self.chat_drawn();
        self.offers_in_sight(&ui::chat::cards_in_sight(ctx, &self.chat_ui, main, drawn));
    }

    /// What `link` opens waits behind the photo mode (`link_waits_behind`).
    pub(super) fn photo_link_waits(&self, link: &AppLink) -> bool {
        let facts = self.photo_chat_facts();
        link_waits_behind(link, facts.outfit, self.snapshots.chat_over.shown(facts).is_some())
    }

    /// What a menu of the chat's asks, before it is done.
    pub(super) fn photo_menu_says(&mut self, action: &CtxAction) {
        if self.photo_full_frame() && menu_waits_behind(action) {
            self.photo_window_waits();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    const NONE: Facts = Facts {
        panel: false,
        outside: false,
        own_outside: false,
        outfit: false,
    };
    /// Conversations live on another screen.
    const ELSEWHERE: Facts = Facts {
        panel: true,
        outside: true,
        own_outside: false,
        outfit: false,
    };

    /// Asked for over the picture, Conversations open.
    fn asked() -> PhotoChat {
        PhotoChat {
            over: true,
            main: true,
            inside: true,
            ..Default::default()
        }
    }

    #[test]
    fn photo_mode_opens_with_a_clear_view_and_keeps_windows_outside() {
        let closed = PhotoChat::default();
        assert_eq!(closed.shown(Facts { panel: true, ..NONE }), None, "open before: out of sight");
        assert_eq!(closed.shown(ELSEWHERE), Some(PhotoWindows::OutsideOnly));
        let own = Facts { own_outside: true, ..NONE };
        assert_eq!(closed.shown(own), Some(PhotoWindows::OutsideOnly));
        assert_eq!(asked().shown(NONE), Some(PhotoWindows::Raised));
        assert_eq!(asked().shown(own), Some(PhotoWindows::Raised));
        // closed, wherever it last was
        assert_eq!(closed.shown(Facts { outside: true, ..NONE }), None);
    }

    #[test]
    fn the_outfit_photo_has_no_chat() {
        let outfit = Facts { outfit: true, ..ELSEWHERE };
        let mut chat = asked();
        assert_eq!(chat.shown(outfit), None);
        assert!(!chat.lit(outfit));
        chat.follow(true, outfit);
        assert!(!chat.over && !chat.main);
    }

    #[test]
    fn the_button_is_lit_while_the_chat_is_in_use() {
        assert!(!PhotoChat::default().lit(Facts { panel: true, ..NONE }), "put away");
        assert!(asked().lit(NONE));
        assert!(PhotoChat::default().lit(ELSEWHERE));
    }

    /// Conversations closed by its cross: a conversation's own window stays,
    /// and the chat is over once the last one closes.
    #[test]
    fn the_last_window_closed_ends_the_chat() {
        let mut chat = asked();
        chat.set_main(false);
        chat.settle(true);
        assert!(chat.over, "a conversation in its own window");
        assert!(!chat.main_open(NONE));
        chat.settle(false);
        assert!(!chat.over);
    }

    #[test]
    fn a_conversation_asked_for_opens_the_chat_over_the_picture() {
        let mut chat = PhotoChat::default();
        chat.set_main(true);
        assert!(chat.over && chat.main_open(NONE));
        let mut chat = PhotoChat::default();
        chat.set_main(false);
        assert!(!chat.over, "nothing asked");
    }

    #[test]
    fn leaving_photo_mode_ends_it_once() {
        let mut chat = asked();
        assert!(!chat.follow(true, NONE) && chat.over);
        assert!(chat.follow(false, Facts { panel: true, ..NONE }), "it ends");
        assert!(!chat.over && !chat.main);
        assert!(!chat.follow(false, NONE), "once");
        // the next one starts with a clear view
        assert!(!chat.follow(true, Facts { panel: true, ..NONE }));
        assert!(!chat.over);
    }

    #[test]
    fn conversations_brought_back_inside_shows_over_the_picture() {
        let inside = Facts { panel: true, ..NONE };
        let mut chat = PhotoChat::default();
        chat.follow(true, ELSEWHERE);
        assert!(!chat.over);
        chat.follow(true, inside);
        assert!(chat.over && chat.main);
        // not once the photo mode is over, nor the next time it opens
        let mut chat = PhotoChat::default();
        chat.follow(true, ELSEWHERE);
        chat.follow(false, inside);
        chat.follow(true, inside);
        assert!(!chat.over);
    }

    /// Opened over the picture, then moved to another screen: that window's
    /// own flag closes it, at once.
    #[test]
    fn conversations_taken_out_is_the_outside_window_s_again() {
        let mut chat = asked();
        chat.follow(true, ELSEWHERE);
        chat.settle(false);
        assert_eq!(chat.shown(ELSEWHERE), Some(PhotoWindows::OutsideOnly));
        assert!(chat.main_open(ELSEWHERE) && chat.lit(ELSEWHERE));
        // closed there
        let closed = Facts { panel: false, ..ELSEWHERE };
        chat.follow(true, closed);
        assert!(!chat.main_open(closed) && !chat.lit(closed));
        assert_eq!(chat.shown(closed), None);
    }

    /// A card's video stops as the chat leaves the picture, not one playing
    /// since before the photo mode.
    #[test]
    fn the_chat_leaves_the_picture_once() {
        let mut chat = asked();
        assert!(!PhotoChat::default().leaves(false), "never shown");
        assert!(!chat.leaves(true));
        assert!(chat.leaves(false));
        assert!(!chat.leaves(false));
        // the photo mode ended with it open: the next one shows none
        assert!(!chat.leaves(true));
        chat.follow(false, NONE);
        chat.follow(true, NONE);
        assert!(!chat.leaves(false));
    }

    #[test]
    fn escape_closes_the_chat_before_the_photo_mode() {
        let mut chat = asked();
        assert!(chat.keeps_full_frame(), "open: Escape is its");
        assert!(chat.escape(), "the chat took it");
        assert!(!chat.over && !chat.main);
        assert!(chat.keeps_full_frame(), "the press that closed it");
        assert!(!chat.keeps_full_frame(), "the next one leaves the view");
        assert!(!chat.escape(), "the next one is the photo mode's");
    }

    #[test]
    fn what_opens_another_window_is_said() {
        let id = Uuid::from_u128(1);
        for waits in [CtxAction::Profile(id), CtxAction::RosterProfile(id), CtxAction::PayResident(id)] {
            assert!(menu_waits_behind(&waits));
        }
        // in the chat's own windows, or nothing to see
        for here in [
            CtxAction::Im(id),
            CtxAction::ShowHistory(Some(id)),
            CtxAction::OfferTeleport(id),
            CtxAction::ToggleBlock(id),
        ] {
            assert!(!menu_waits_behind(&here));
        }
        let agent = |verb| AppLink::Agent { id, verb };
        for chat in [false, true] {
            for waits in [AppLink::Group(id), agent(AgentVerb::Pay)] {
                assert!(link_waits_behind(&waits, false, chat), "{waits:?}");
            }
            // (a block is done at once)
            assert!(!link_waits_behind(&agent(AgentVerb::Mute), false, chat));
            assert!(!link_waits_behind(&agent(AgentVerb::Im), false, chat), "over the picture");
            assert!(link_waits_behind(&agent(AgentVerb::Im), true, chat), "the outfit's has no chat");
            assert_eq!(link_waits_behind(&agent(AgentVerb::RequestFriend), false, chat), !chat);
        }
        use ui::contacts::ContactsAction;
        use ui::people::PeopleAction;
        assert!(contacts_wait_behind(&ContactsAction::Profile(id)));
        assert!(!contacts_wait_behind(&ContactsAction::Im(id)));
        assert!(people_wait_behind(&PeopleAction::Contacts(ContactsAction::SearchGroups)));
        assert!(!people_wait_behind(&PeopleAction::OpenIm(id)));
    }
}
