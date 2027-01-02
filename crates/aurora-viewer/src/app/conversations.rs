// Original copyright notices of the code this file ports or follows, from the
// Firestorm sources (indra/):
//   [Firestorm] newview/fsfloaterim.cpp, newview/fsfloaterimcontainer.cpp,
//   newview/llavataractions.cpp, newview/llgiveinventory.cpp,
//   newview/llimview.cpp
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
//     with changes by Cinder Roxley (FS:CR, conversations open on offline
//     messages)
//   [Firestorm] newview/llfloaterconversationpreview.cpp
//     Copyright (C) 2012, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Aurora Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! The chat's windows for a frame: Conversations, the conversations and the
//! Contacts in windows of their own, the history and their dialogs, and what
//! they ask. Drawn by the ordinary frame (`draw_ui`) and by the photo mode's
//! (app/photo_chat.rs), which keeps an open flag of its own.

use super::*;
use std::collections::HashMap;

impl App {
    /// What is asked of the People list, its Contacts tab's included, is
    /// returned: it waits for the People window's own (`on_people_action`).
    pub(super) fn conversation_windows(
        &mut self,
        ctx: &egui::Context,
        p: &crate::theme::Palette,
        voice_levels: &HashMap<uuid::Uuid, (f32, bool)>,
        a: &mut UiActions,
    ) -> Vec<ui::people::PeopleAction> {
        let icons = &self.skin.icons;
        // (over the photo mode, that one's own: app/photo_chat.rs)
        let mut open = self.conversations_open();
        open_conversations_for_focus(ctx, &self.world, &self.chat_ui, &mut open);
        // another window than the chat's opened: the photo mode says so
        let mut elsewhere = false;
        let mut inventory_asked = false;
        let mut contact_actions = Vec::new();
        self.chat_ui.set_style(self.settings.chat_style);
        self.chat_ui.voice_on = self.settings.audio.voice_enabled;
        self.chat_ui.conversation_voice_indicator = self.settings.audio.conversation_voice_indicator;
        self.chat_ui.mic = (!self.settings.audio.mic_hold).then_some(self.mic_on);
        if self.world.calls.active.is_some() {
            self.chat_ui.volumes.clone_from(&self.world.calls.volumes);
            self.chat_ui.output_devices.clone_from(&self.options_ui.output_devices);
            self.chat_ui.output_device.clone_from(&self.settings.audio.output_device);
        }
        self.chat_ui.timestamps_nearby = self.settings.chat_timestamps_nearby;
        self.chat_ui.timestamps_im = self.settings.chat_timestamps_im;
        // AURORA_DEMO_OBJECT_CHAT=…:on or AURORA_DEMO_KEYWORDS=quiet:
        // for the run, nothing saved
        self.chat_ui.compact_automated =
            self.settings.compact_automated_chat || (self.demo && (crate::demo::object_chat::on() || crate::demo::keywords::quiet()));
        self.chat_ui.compact_im_notices =
            self.settings.compact_im_system_lines || (self.demo && crate::demo::object_chat::scene().is_some_and(|s| s.im_lines));
        // AURORA_DEMO_EMOTES=…:on: for the run, nothing saved
        self.chat_ui.group_emotes = self.settings.group_emotes || (self.demo && crate::demo::emotes_grouped());
        // AURORA_CHAT_USERNAMES=0|1: for the run, nothing saved
        self.chat_ui.hide_usernames = crate::ui::chat::hides_usernames(self.settings.chat_show_usernames);
        self.chat_ui.show_channel = self.settings.show_chat_channel || self.chat_ui.demo_channel;
        // the Legacy chat style keeps its own switch; both are off by
        // default, and the arrow beside the emoji buttons turns the
        // one of the style in use. The demo switch shows the row
        // whatever they say: its arrow hides it for the run, nothing
        // saved
        let demo_row = self.demo && crate::demo::recent_emojis_on();
        if self.chat_ui.recent_emojis.take_toggle() {
            if demo_row {
                self.chat_ui.recent_emojis.demo_hidden ^= true;
            } else {
                let switch = self.settings.recent_emojis_switch();
                *switch = !*switch;
                self.settings.save();
            }
        }
        self.chat_ui.recent_emojis.enabled = if demo_row {
            !self.chat_ui.recent_emojis.demo_hidden
        } else {
            *self.settings.recent_emojis_switch()
        };
        self.chat_ui.recent_emojis.above = self.settings.chat_style != crate::settings::ChatStyle::Legacy;
        // AURORA_DEMO_EMOJI_TOGGLE chooses for the run, nothing saved
        self.chat_ui.recent_emojis.control = self.recent_emojis_control();
        self.chat_ui.send_typing = self.settings.send_typing_state;
        self.chat_ui.typing_chevron = self.settings.typing_chevron;
        // the Legacy Viewer's conversation options, read by the tabs
        // and the lines drawn after this (AURORA_DEMO_CONV_OPTIONS=…:on
        // turns them all on for the run, nothing saved)
        let mut conversation_options = self.settings.conversation_options;
        if self.demo {
            crate::demo::conv_options::force(&mut conversation_options);
        }
        ui::chat::conversation_options::publish(conversation_options);
        // PlainTextChatHistory, for the Lines style's lines
        // (AURORA_CHAT_PLAIN_TEXT=0|1: for the run, nothing saved)
        self.chat_ui.plain_text = ui::chat::conversation_options::plain_text_override().unwrap_or(conversation_options.plain_text);
        // FSOpenIMContainerOnOfflineMessage
        if std::mem::take(&mut self.world.social.offline_ims) && conversation_options.open_on_offline {
            self.chat_ui.open_unasked(ctx, &mut open);
        }
        self.chat_ui.flash_unread = self.settings.flash_unread_conversations;
        self.chat_ui.unread_mark = self
            .demo
            .then(ui::chat::sidebar::demo_unread_mark)
            .flatten()
            .unwrap_or(self.settings.conversation_unread_mark);
        self.chat_ui.follow_column_setting(self.settings.chat_column_collapsed);
        self.chat_ui.own_windows = self.conversations_own_windows();
        // AURORA_DEMO_CONV_POPOUT: at frame 640, the friend's IM and
        // the group popped out, or the group opened with the option
        // on, their windows at the left of the Conversations window
        if self.demo
            && self.frame_count == 640
            && let Some(mode) = crate::demo::popout_scenario()
        {
            let size = egui::vec2(394.0, 332.0);
            let group = Some(crate::demo::DEMO_GROUP1);
            match mode {
                crate::demo::Popout::Hand => {
                    self.chat_ui
                        .demo_pop_out(ctx, Some(crate::demo::DEMO_FRIEND), egui::pos2(40.0, 60.0), size);
                    self.chat_ui.demo_pop_out(ctx, group, egui::pos2(40.0, 420.0), size);
                }
                crate::demo::Popout::Option => {
                    self.world.social.focus_im = group;
                    ui::chat::demo_place_window(ctx, group, egui::pos2(40.0, 60.0), size);
                }
                crate::demo::Popout::Nearby | crate::demo::Popout::NearbyOut | crate::demo::Popout::NearbyClosed => {
                    self.world.social.ims.clear();
                    self.world.social.focus_im = None;
                    self.chat_ui.selected = None;
                    self.chat_ui.contacts = false;
                    if mode == crate::demo::Popout::NearbyClosed {
                        // nothing is left for Conversations to show
                        // (as AURORA_DEMO_CONTACTS=hidden does)
                        self.settings.show_contacts_tab = false;
                    }
                    if mode != crate::demo::Popout::Nearby {
                        self.chat_ui.demo_pop_out(ctx, None, egui::pos2(40.0, 60.0), size);
                    }
                }
            }
        }
        if self.demo && matches!(self.frame_count, 760 | 900) && crate::demo::popout_scenario() == Some(crate::demo::Popout::NearbyClosed) {
            if self.frame_count == 760 {
                self.chat_ui.demo_close_nearby(ctx);
            } else {
                ui::widgets::toggle_floater(ctx, "conversations", &mut open);
            }
        }
        // the cards under links, their videos played by the media
        // plugins' browser
        self.chat_ui.previews.settings.clone_from(&self.settings.link_previews);
        self.chat_ui.previews.demo = self.demo && crate::demo::previews_offline();
        // the GIF picker of the fields (#932): made here in the demo's
        // GIF scenarios, the real settings and keys otherwise
        self.chat_ui.gifs.settings.clone_from(&self.settings.gifs);
        // no request above the account's content access (#5835)
        self.chat_ui.gifs.access = self.world.agent_access();
        self.chat_ui.gifs.demo = self.demo && crate::demo::gifs_scenario().is_some_and(crate::demo::Gifs::made_here);
        self.chat_ui.previews.web = self.chat_ui.previews.playing().then(|| ui::chat::previews::WebEnv {
            paths: self.media.plugins(&self.settings.media).cloned(),
            browser: crate::media::browser_settings(&crate::settings::cache_dir(), aurora_i18n::grid_language(), &self.settings.media),
        });
        // who hears the nearby chat, and who of them types (the
        // radar's avatars in chat range, `World::is_typing_nearby`;
        // never one whose chat is blocked, #1395)
        let chat_ranges = crate::world::radar::chat_ranges();
        self.chat_ui.nearby_count = ui::chat::earshot_count(
            self.radar.entries().filter(|e| !e.left_behind).map(|e| e.range),
            self.chat_ui.earshot_range(chat_ranges),
        );
        self.chat_ui.nearby_typing.clear();
        let say = chat_ranges.say;
        for e in self.radar.entries() {
            if !e.left_behind && e.range.is_some_and(|d| d <= say) && e.typing && !self.world.nearby_typing_hidden(&e.id) {
                self.chat_ui.nearby_typing.push(e.id);
            }
        }
        // AURORA_DEMO_CONV=aurora / bubbles: someone types in the
        // conversation shown (the friend's tab says so in the window
        // of tabs)
        match crate::demo::bubbles_scenario() {
            Some(crate::demo::Bubbles::Local) if crate::demo::aurora_scenario().is_some() => {
                self.chat_ui.nearby_count = self.chat_ui.nearby_count.max(3);
                self.chat_ui.nearby_typing = vec![crate::demo::DEMO_NOVA];
            }
            Some(crate::demo::Bubbles::Friend | crate::demo::Bubbles::Legacy) => {
                self.world.social.set_typing(crate::demo::DEMO_FRIEND, true)
            }
            _ => {}
        }
        // AURORA_DEMO_FLASH: Tess writes now and then
        if self.demo
            && let Some(ev) = crate::demo::flash_message(self.world.agent_id, self.radar_clock.elapsed().as_secs_f64())
        {
            self.world.apply(ev);
        }
        // AURORA_DEMO_CHAT_LINES=stagger: the nearby chat lines said
        // one at a time
        if self.demo
            && self.in_world()
            && let Some(ev) = crate::demo::chat_lines_due()
        {
            self.world.apply(ev);
        }
        // AURORA_DEMO_SNOOZE: Tess writes in the group chat, which
        // `auto` snoozes by itself
        if self.demo && self.in_world() {
            if let Some(ev) = crate::demo::snooze_message(self.world.agent_id) {
                self.world.apply(ev);
            }
            if crate::demo::snooze_now() {
                Self::ask_or_snooze(
                    &self.settings,
                    self.demo,
                    &mut self.world,
                    &mut self.chat_ui,
                    crate::demo::DEMO_GROUP1,
                );
            }
        }
        // AURORA_DEMO_GROUP_ERROR: the server fails on our group line
        if self.demo && self.in_world() {
            crate::demo::group_error::frame(&mut self.world);
        }
        // AURORA_DEMO_CONV_SCROLL=new: the friend writes while we read
        // higher up
        if self.demo {
            crate::demo::conv_scroll_new(&mut self.world, self.chat_ui.demo_scrolled);
        }
        // AURORA_DEMO_CONV=aurora: the group's call rings without us
        if let Some(scene) = crate::demo::aurora_scenario() {
            // call-away: the call opened its conversation; once it
            // is connected the nearby chat comes back
            static AWAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if scene.away
                && self
                    .world
                    .calls
                    .active
                    .as_ref()
                    .is_some_and(|c| c.state == crate::world::calls::CallState::Connected)
                && !AWAY.swap(true, std::sync::atomic::Ordering::Relaxed)
            {
                self.chat_ui.selected = None;
            }
            if scene.call == Some(crate::demo::AuroraCall::Ongoing) && self.world.calls.invite_for(&crate::demo::DEMO_GROUP1).is_some() {
                self.world
                    .answer_call_invite(crate::demo::DEMO_GROUP1, crate::world::calls::InviteAnswer::Decline);
            }
        }
        // Conversations › Contacts in Aurora's look of People: its
        // friends tab
        let people_aurora = !self.settings.classic_people && !(self.demo && crate::demo::people::legacy());
        let friends_before = self.settings.friends_list.clone();
        // its Groups pill is the Legacy look's Groups tab, kept in
        // the settings
        if people_aurora {
            self.contacts_people_ui.pane_groups = self.settings.contacts.tab == 1;
        }
        let pane_groups_before = self.contacts_people_ui.pane_groups;
        let second_life = self.second_life();
        let contacts_radar = ui::people::RadarData {
            radar: &self.radar,
            settings: &mut self.settings.radar,
            voice: voice_levels,
            draw_distance: self.settings.draw_distance,
            second_life,
            now: self.radar_clock.elapsed().as_secs_f64(),
            pics: &self.avatar_pics,
        };
        let friends = people_aurora.then_some(ui::people::FriendsPane {
            st: &mut self.contacts_people_ui,
            data: &contacts_radar,
            settings: &mut self.settings.friends_list,
            images: &self.ui_images,
        });
        let mut contacts_people = Vec::new();
        let mut snoozes = Vec::new();
        let conversation_actions = ui::chat::show(
            ctx,
            p,
            icons,
            &mut self.emoji,
            &self.avatar_pics,
            &self.ui_images,
            &mut self.world,
            &self.gesture_state.manager,
            &mut self.chat_ui,
            &mut self.contacts_ui,
            &mut self.settings.contacts,
            self.settings.show_contacts_tab,
            friends,
            &mut open,
        );
        // the torn-off Contacts window, in the look of the tab it
        // left (#961): the friends pane where Conversations shows it
        // (Aurora's People in the workspace), the contact list
        // otherwise
        if self.settings.contacts.torn_off {
            let mut contacts_open = self.panels.contacts;
            let pics = ui::contacts::Pics {
                avatars: &self.avatar_pics,
                images: &self.ui_images,
            };
            let workspace = self.chat_ui.demo_style.unwrap_or(self.chat_ui.style).workspace();
            let friends = (people_aurora && workspace).then_some(ui::people::FriendsPane {
                st: &mut self.contacts_people_ui,
                data: &contacts_radar,
                settings: &mut self.settings.friends_list,
                images: &self.ui_images,
            });
            let (contacts, people) = ui::contacts::window(
                ctx,
                p,
                &mut self.world,
                &mut self.contacts_ui,
                &mut self.settings.contacts,
                &pics,
                friends,
                &mut contacts_open,
            );
            contact_actions.extend(contacts);
            contacts_people.extend(people);
            self.panels.contacts = contacts_open;
        }
        for c in conversation_actions {
            match c {
                ui::chat::ConvAction::ColumnCollapsed(collapsed) => {
                    // (demo mode: this session only, never the file)
                    if self
                        .chat_ui
                        .column_collapsed_by_button(&mut self.settings.chat_column_collapsed, collapsed, self.demo)
                    {
                        self.settings.save();
                    }
                }
                ui::chat::ConvAction::Local(out) => a.chat = Some(out),
                ui::chat::ConvAction::Im { to, text } => a.ims.push((to, text)),
                ui::chat::ConvAction::SendSysinfo(to) => a.sysinfo.push(to),
                ui::chat::ConvAction::OfferTeleport(id) => a.offer_tp.push(id),
                ui::chat::ConvAction::ToggleBlock(id) => a.ctx_action = Some(ui::context::CtxAction::ToggleBlock(id)),
                ui::chat::ConvAction::Close(id) => self.chat_ui.close_im(&mut self.world, id),
                ui::chat::ConvAction::CloseAll => self.chat_ui.request_close_all(&mut self.world, self.settings.confirm_close_all_ims),
                ui::chat::ConvAction::Call(id) => a.ctx_action = Some(ui::context::CtxAction::Call(id)),
                ui::chat::ConvAction::HangUp => self.world.end_call(),
                ui::chat::ConvAction::ToggleMic => {
                    // (toggle_mic, written out)
                    if self.speak_denied().is_none() {
                        self.mic_on = !self.mic_on;
                    }
                }
                ui::chat::ConvAction::AnswerCall { session, answer } => self.world.answer_call_invite(session, answer),
                ui::chat::ConvAction::PickPeople(conversation) => self.call_invite_ui.pick_for(conversation),
                ui::chat::ConvAction::AddPeople(conversation, ids) => self.call_invite_ui.add(&mut self.world, conversation, ids),
                ui::chat::ConvAction::SetVolume(id, v) => {
                    self.world.calls.set_volume(id, v);
                    // saved once the slider rests
                    self.volumes_save_at = Some(Instant::now() + std::time::Duration::from_millis(500));
                }
                ui::chat::ConvAction::Snooze(id) => snoozes.push(id),
                ui::chat::ConvAction::BlockGroupChat(id) => {
                    self.world.conversation_closed(&id);
                    self.world.set_group_chat_blocked(id, true);
                    self.chat_ui.forget(id);
                    self.chat_ui.selected = None;
                }
                ui::chat::ConvAction::OpenPeople(tab) => {
                    ui::widgets::open_floater(&self.egui_ctx, ui::people::WINDOW, &mut self.panels.people);
                    self.panels.people_tab = tab;
                    elsewhere = true;
                }
                // a conversation's header, members and participants name their people
                // whoever is around (`chat::conversation_names`)
                ui::chat::ConvAction::Profile(id) => {
                    self.profile_ui.open_in(&mut self.world, crate::world::names::NameScope::Roster, id);
                    elsewhere = true;
                }
                ui::chat::ConvAction::Contacts(c) => contact_actions.push(c),
                ui::chat::ConvAction::People(pa) => contacts_people.push(pa),
                ui::chat::ConvAction::OpenIm(id) => self.world.start_text_conference(vec![id]),
                ui::chat::ConvAction::StartGroupChat(group) => self.world.start_group_chat(group, true),
                ui::chat::ConvAction::Typing { to, typing } => a.typing.push(self.typing_notice(to, typing)),
                // the inventory's Share dialog confirms, then gives
                // (LLGiveInventory::doGiveInventoryItem)
                ui::chat::ConvAction::GiveItems { to, items } => {
                    self.log_inventory_give_drop(&items);
                    self.inventory_ui.dialog = Some(ui::inventory::EditDialog::Share(items, vec![to]));
                    self.inventory_ui.share_in_session = Some(to);
                }
                // shown and in front even when already open
                // (LLAvatarActions::share → showInstance), else the
                // menu entry seems to do nothing (#627)
                ui::chat::ConvAction::OpenInventory => inventory_asked = true,
                ui::chat::ConvAction::SetOutputDevice(device) => {
                    self.settings.audio.output_device = device;
                    self.settings.save();
                }
                ui::chat::ConvAction::ListOutputDevices => {
                    self.device_lister.request();
                }
                // done by the window before it returns
                ui::chat::ConvAction::PopOut(_) | ui::chat::ConvAction::DockBack(_) | ui::chat::ConvAction::PopOutAt(..) => {}
            }
        }
        self.set_conversations_open(open);
        for group in snoozes {
            Self::ask_or_snooze(&self.settings, self.demo, &mut self.world, &mut self.chat_ui, group);
        }
        if let Some((group, minutes)) = ui::chat::snooze::dialog(ctx, p, &self.world, &mut self.chat_ui) {
            Self::snooze_group_chat(&mut self.world, &mut self.chat_ui, group, minutes.saturating_mul(60));
        }
        // a link's menu hid the previews of its site
        if let Some(site) = self.chat_ui.previews.hide_site.take()
            && !self.settings.link_previews.hidden_sites.contains(&site)
        {
            self.settings.link_previews.hidden_sites.push(site);
            self.settings.save();
        }
        // the player's own volume slider moved: the next video
        // starts there (#848); saved with the settings, like the
        // volumes of Sound and voice
        if let Some(volume) = crate::link_preview::take_video_volume() {
            log::info!("link previews: video volume kept at {:.0} %", volume * 100.0);
            self.settings.link_previews.video_volume = volume;
        }
        // a player's cog: the video settings
        if std::mem::take(&mut self.chat_ui.previews.open_settings) {
            ui::widgets::open_floater(&self.egui_ctx, ui::options::WINDOW, &mut self.panels.settings);
            self.options_ui.open_videos();
            elsewhere = true;
        }
        // the GIF picker's favourites, its last tab or its random id
        if std::mem::take(&mut self.chat_ui.gifs.changed) {
            self.settings.gifs.clone_from(&self.chat_ui.gifs.settings);
            self.settings.save();
        }
        if std::mem::take(&mut self.chat_ui.gifs.open_settings) {
            self.chat_ui.gif_open = false;
            ui::widgets::open_floater(&self.egui_ctx, ui::options::WINDOW, &mut self.panels.settings);
            self.options_ui.open_gifs();
            elsewhere = true;
        }
        // a YouTube video playing in its window, or a card's that stopped
        // being drawn
        self.chat_ui.previews.player_window(ctx, p);
        if self.contacts_people_ui.pane_groups != pane_groups_before {
            self.settings.contacts.tab = u8::from(self.contacts_people_ui.pane_groups);
            // (demo mode: this session only, never the file)
            if !self.demo {
                self.settings.save();
            }
        }
        if self.settings.friends_list != friends_before {
            self.settings.save();
        }
        // the stitched history of a direct conversation, once read;
        // a delete closes the window (invalidateHistory)
        if std::mem::take(&mut self.world.chat_service.close_preview) {
            self.history_ui.close_stitched();
        }
        if let Some(id) = self.history_ui.stitched_waiting()
            && let Some(rows) = self.world.chat_service.take_preview(id)
        {
            self.history_ui.set_stitched(
                crate::world::World::service_entries(&rows, self.world.agent_id, id),
                self.world.chat_log.dir().map(std::path::Path::to_path_buf),
            );
        }
        if let Some(ui::chat::history::HistoryAction::OpenFolder(dir)) = self.history_ui.show(
            ctx,
            p,
            &self.skin.icons,
            &mut self.emoji,
            &self.avatar_pics,
            &self.world,
            &mut self.chat_ui.wanted_names,
            &mut self.chat_ui.wanted_pics,
        ) && let Err(e) = crate::logging::open_directory(&dir)
        {
            log::warn!("cannot open the transcripts folder: {e}");
        }
        // their confirmations, also asked from the other menus
        contact_actions.extend(ui::contacts::dialog_windows(
            ctx,
            p,
            &mut self.world,
            &mut self.contacts_ui,
            &self.avatar_pics,
        ));
        // residents added to a conversation: a conversation with one
        // resident that became a conference closes (FSFloaterIM::
        // addP2PSessionParticipants)
        if let Some(closed) = self.call_invite_ui.show(ctx, p, &mut self.world) {
            self.world.leave_session(closed);
            self.chat_ui.forget(closed);
        }
        for c in contact_actions {
            elsewhere |= photo_chat::contacts_wait_behind(&c);
            self.on_contacts_action(c, a);
        }
        if inventory_asked {
            self.show_inventory_for_chat();
        }
        if elsewhere {
            self.photo_window_waits();
        }
        contacts_people
    }

    /// LLIMModel::sendTypingState: to the resident, in the session of the two
    /// of us (agent XOR other).
    pub(super) fn typing_notice(&self, to: uuid::Uuid, typing: bool) -> NetCommand {
        NetCommand::SendImDialog {
            to,
            dialog: if typing {
                crate::world::IM_TYPING_START
            } else {
                crate::world::IM_TYPING_STOP
            },
            id: uuid::Uuid::from_u128(self.world.agent_id.as_u128() ^ to.as_u128()),
            message: "typing".to_owned(),
            bucket: Vec::new(),
        }
    }

    /// "Close all IM conversations" during a voice call: the question first.
    /// Asked from the chat and from its button's menu.
    pub(super) fn close_all_question(&mut self, ctx: &egui::Context, p: &crate::theme::Palette) {
        if self.chat_ui.close_all_dialog(ctx, p, &mut self.world) {
            self.settings.confirm_close_all_ims = false;
            // (demo mode: this session only, never the file)
            if !self.demo {
                self.settings.save();
            }
        }
    }

    /// The chat asks for the inventory: shown and in front even when already
    /// open (LLAvatarActions::share → showInstance), else the menu entry
    /// seems to do nothing (#627). Over the photo mode, the one over the
    /// picture (app/photo_inventory.rs).
    pub(super) fn show_inventory_for_chat(&mut self) {
        if self.photo_full_frame() {
            self.photo_inventory_show();
        } else {
            ui::widgets::open_floater(&self.egui_ctx, "inventory", &mut self.panels.inventory);
            self.egui_ctx
                .move_to_top(egui::LayerId::new(egui::Order::Middle, egui::Id::unique("inventory")));
        }
    }

    /// What a click in People, or in Conversations › Contacts, asks.
    pub(super) fn on_people_action(&mut self, ctx: &egui::Context, pa: ui::people::PeopleAction, a: &mut UiActions) {
        match pa {
            ui::people::PeopleAction::OpenIm(id) => {
                self.open_conversation_to_type(id);
            }
            ui::people::PeopleAction::OfferTeleport(id) => a.offer_tp.push(id),
            ui::people::PeopleAction::Contacts(c) => self.on_contacts_action(c, a),
            ui::people::PeopleAction::Profile(id) => self.profile_ui.open(&mut self.world, id),
            ui::people::PeopleAction::RosterProfile(id) => {
                self.profile_ui.open_in(&mut self.world, crate::world::names::NameScope::Roster, id);
            }
            ui::people::PeopleAction::ZoomRefused { name, why } => {
                let meters = |d: f32| aurora_i18n::number(f64::from(d), 0);
                let text = match why {
                    ui::people::ZoomRefusal::BeyondDrawDistance { range, draw_distance } => aurora_i18n::tr!(
                        "radar-zoom-beyond-draw-distance",
                        name = name,
                        distance = meters(range),
                        draw = meters(draw_distance)
                    ),
                    ui::people::ZoomRefusal::Unplaced => aurora_i18n::tr!("radar-zoom-unplaced", name = name),
                };
                self.world.system_message(text);
            }
            ui::people::PeopleAction::GroupChat(id) => {
                self.world.ui_sounds.push(UiSound::StartIm);
                self.world.start_group_chat(id, true);
                self.show_conversations();
            }
            ui::people::PeopleAction::GroupNotices(id, on) => self.world.groups.set_accept_notices(id, on),
            ui::people::PeopleAction::ModifyRights { friend, rights, grant } => self.contacts_ui.ask_modify_rights(friend, rights, grant),
            ui::people::PeopleAction::PickFriend => self.contacts_ui.pick_new_friend(),
            ui::people::PeopleAction::ConversationLog => {
                ui::widgets::toggle_floater(ctx, ui::conversation_log::WINDOW, &mut self.panels.conversation_log)
            }
            ui::people::PeopleAction::Unblock(id, name) => {
                self.world.unblock_row(id, &name);
                self.clear_local_blocks(id);
            }
            ui::people::PeopleAction::PartBlock { id, part, on } => self.set_partial_block(id, part, on),
            ui::people::PeopleAction::BlockByName(name) => {
                if let Err(e) = self.world.block(uuid::Uuid::nil(), &name, crate::world::mutes::MuteType::ByName) {
                    self.world.system_message(e);
                }
            }
            ui::people::PeopleAction::BlockFlag { id, name, kind, flag, on } => {
                if on {
                    if let Err(e) = self.world.block_flags(id, &name, kind, flag) {
                        self.world.system_message(e);
                    }
                } else {
                    self.world.unblock(id, &name, flag);
                }
            }
            ui::people::PeopleAction::SearchGroups => {
                ui::widgets::open_floater(&self.egui_ctx, ui::search::WINDOW, &mut self.panels.search);
                self.search_ui.open_tab(crate::world::search::Tab::Groups);
            }
            ui::people::PeopleAction::GroupData(group) => self.world.group_data.open(group, true),
            ui::people::PeopleAction::GroupTitle { group, role } => self.world.group_data.set_title(group, role),
            ui::people::PeopleAction::GroupFlags { group, notices, profile } => self.world.groups.set_flags(group, notices, profile),
            ui::people::PeopleAction::InviteToGroup(group) => self.group_profile_ui.open_with_invite(&mut self.world, group),
        }
    }
}
