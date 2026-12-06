use super::*;

impl HubController {
    pub fn chats_refresh_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chats aktualisieren",
            InterfaceLanguage::English => "Refresh Chats",
        }
    }

    pub fn chats_empty_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Noch keine Chats im lokalen Cache",
            InterfaceLanguage::English => "No Chats in the local cache yet",
        }
    }

    pub fn chats_draft_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Nachricht",
            InterfaceLanguage::English => "Message",
        }
    }

    pub fn chats_send_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Senden",
            InterfaceLanguage::English => "Send",
        }
    }

    pub fn chats_back_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zurück",
            InterfaceLanguage::English => "Back",
        }
    }

    pub fn chats_place_call_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anrufen",
            InterfaceLanguage::English => "Call",
        }
    }

    pub fn chats_summarize_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zusammenfassen",
            InterfaceLanguage::English => "Summarize",
        }
    }

    pub fn chats_translate_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Übersetzen",
            InterfaceLanguage::English => "Translate",
        }
    }

    pub fn meeting_chat_label(&self) -> &'static str {
        let _ = self;
        "Meeting"
    }

    pub fn chats_heading(&self) -> &'static str {
        let _ = self;
        "Chats"
    }

    pub fn chats_code_block_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Codeblock",
            InterfaceLanguage::English => "Code block",
        }
    }

    pub fn chats_channels_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kanäle",
            InterfaceLanguage::English => "Channels",
        }
    }

    pub fn chats_triage_tab_label(&self, tab: ChatTriageTab) -> &'static str {
        match (self.interface_language, tab) {
            (InterfaceLanguage::German, ChatTriageTab::All) => "Alle",
            (InterfaceLanguage::German, ChatTriageTab::Unread) => "Ungelesen",
            (InterfaceLanguage::German, ChatTriageTab::Mentions) => "@Erwähnt",
            (InterfaceLanguage::English, ChatTriageTab::All) => "All",
            (InterfaceLanguage::English, ChatTriageTab::Unread) => "Unread",
            (InterfaceLanguage::English, ChatTriageTab::Mentions) => "@Mentioned",
        }
    }

    pub fn chats_filter_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chats filtern…",
            InterfaceLanguage::English => "Filter chats…",
        }
    }

    /// Pane heading for the active Chats, Groups, or Channels list.
    pub fn list_pane_heading(&self) -> &'static str {
        match self.section {
            HubSection::Groups => self.rail_hover_name(HubSection::Groups),
            HubSection::Channels => self.chats_channels_heading(),
            _ => self.chats_heading(),
        }
    }

    /// Filter placeholder naming the active list in the active **InterfaceLanguage**.
    pub fn list_filter_placeholder(&self) -> &'static str {
        match (self.interface_language, self.section) {
            (InterfaceLanguage::German, HubSection::Groups) => "Gruppen filtern…",
            (InterfaceLanguage::English, HubSection::Groups) => "Filter groups…",
            (InterfaceLanguage::German, HubSection::Channels) => "Kanäle filtern…",
            (InterfaceLanguage::English, HubSection::Channels) => "Filter channels…",
            (InterfaceLanguage::German, _) => "Chats filtern…",
            (InterfaceLanguage::English, _) => "Filter chats…",
        }
    }

    pub fn chats_navigation_hint_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Navigation",
        }
    }

    pub fn chats_navigation_keys(&self) -> (&'static str, &'static str) {
        let _ = self;
        ("J", "K")
    }

    pub fn chats_empty_filtered_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine passenden Chats",
            InterfaceLanguage::English => "No matching chats",
        }
    }

    pub fn chats_select_conversation_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Conversation auswählen oder J/K drücken",
            InterfaceLanguage::English => "Select a Conversation or press J/K",
        }
    }

    pub fn chats_composer_reply_as_prefix(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Antworten als",
            InterfaceLanguage::English => "Reply as",
        }
    }

    pub fn code_block_copied_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kopiert",
            InterfaceLanguage::English => "Copied",
        }
    }

    pub fn chats_inline_draft_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish Entwurf",
            InterfaceLanguage::English => "Babelfish Draft",
        }
    }

    pub fn chats_inline_draft_apply_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "In Composer",
            InterfaceLanguage::English => "To Composer",
        }
    }

    pub fn chats_inline_draft_dismiss_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verwerfen",
            InterfaceLanguage::English => "Dismiss",
        }
    }

    pub fn chats_composer_markdown_hint(&self) -> &'static str {
        let _ = self;
        "Markdown & ```code```"
    }

    pub fn chats_inspector_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kontext",
            InterfaceLanguage::English => "Context",
        }
    }

    pub fn chats_inspector_call_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anrufen",
            InterfaceLanguage::English => "Call",
        }
    }

    pub fn chats_inspector_calendar_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Termin",
            InterfaceLanguage::English => "Meeting",
        }
    }

    pub fn chats_inspector_mail_label(&self) -> &'static str {
        let _ = self;
        "Mail"
    }

    pub fn chats_inspector_events_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gemeinsame Termine",
            InterfaceLanguage::English => "Shared events",
        }
    }

    pub fn chats_inspector_no_events_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine anstehenden Termine.",
            InterfaceLanguage::English => "No upcoming events.",
        }
    }

    pub fn chats_inspector_mails_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gemeinsame Mails",
            InterfaceLanguage::English => "Linked mail",
        }
    }

    pub fn chats_inspector_no_mails_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine verknüpften Mails.",
            InterfaceLanguage::English => "No linked mail.",
        }
    }

    pub fn calls_heading(&self) -> &'static str {
        let _ = self;
        "Calls & Meetings"
    }

    pub fn chats_untitled_label(&self) -> &'static str {
        let _ = self;
        "Chat"
    }

    pub fn chats_mails_label(&self) -> &'static str {
        let _ = self;
        "Mails"
    }

    pub fn session_kind_label(&self, kind: TeamsAccountKind) -> &'static str {
        let _ = self;
        match kind {
            TeamsAccountKind::Org => "Org",
            TeamsAccountKind::Personal => "Personal",
        }
    }

    pub fn calls_empty_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein verbundener Call",
            InterfaceLanguage::English => "No connected Call",
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn calls_answer_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Annehmen",
            InterfaceLanguage::English => "Answer",
        }
    }

    pub fn calls_accept_audio_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Annehmen (Audio)",
            InterfaceLanguage::English => "Answer (Audio)",
        }
    }

    pub fn calls_accept_video_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Annehmen (Video)",
            InterfaceLanguage::English => "Answer (Video)",
        }
    }

    pub fn calls_media_indicator_label(&self, video: bool) -> &'static str {
        if video { "Video" } else { "Audio" }
    }

    pub fn incoming_call_banner_title(
        &self,
        caller_name: &str,
        video: bool,
        account_name: &str,
    ) -> String {
        let indicator = self.calls_media_indicator_label(video);
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Eingehender {indicator}-Call · {caller_name} · {account_name}")
            }
            InterfaceLanguage::English => {
                format!("Incoming {indicator} Call · {caller_name} · {account_name}")
            }
        }
    }

    pub fn calls_reject_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Ablehnen",
            InterfaceLanguage::English => "Decline",
        }
    }

    pub fn calls_mute_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Stumm",
            InterfaceLanguage::English => "Mute",
        }
    }

    pub fn calls_unmute_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Stumm aufheben",
            InterfaceLanguage::English => "Unmute",
        }
    }

    pub fn call_mute_toggle_label(&self) -> &'static str {
        if self.is_call_muted() {
            self.calls_unmute_label()
        } else {
            self.calls_mute_label()
        }
    }

    pub fn calls_camera_on_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kamera ein",
            InterfaceLanguage::English => "Camera on",
        }
    }

    pub fn calls_camera_off_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kamera aus",
            InterfaceLanguage::English => "Camera off",
        }
    }

    pub fn call_camera_toggle_label(&self) -> &'static str {
        if self.active_call_camera() {
            self.calls_camera_off_label()
        } else {
            self.calls_camera_on_label()
        }
    }

    pub fn calls_default_camera_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Systemstandard-Kamera",
            InterfaceLanguage::English => "System default camera",
        }
    }

    pub fn calls_audio_button_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Audio",
        }
    }

    pub fn calls_noise_suppression_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Rauschunterdrückung",
            InterfaceLanguage::English => "Noise suppression",
        }
    }

    pub fn calls_noise_suppression_label(
        &self,
        mode: xbabel_core::NoiseSuppression,
    ) -> &'static str {
        match (self.interface_language, mode) {
            (_, xbabel_core::NoiseSuppression::Auto) => "Auto (DeepFilterNet3)",
            (_, xbabel_core::NoiseSuppression::Low) => "Low (WebRTC NS)",
            (InterfaceLanguage::German, xbabel_core::NoiseSuppression::Off) => "Off (Musikmodus)",
            (InterfaceLanguage::English, xbabel_core::NoiseSuppression::Off) => "Off (Music mode)",
        }
    }

    pub fn calls_microphone_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Mikrofon",
            InterfaceLanguage::English => "Microphone",
        }
    }

    pub fn calls_speaker_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Lautsprecher",
            InterfaceLanguage::English => "Speaker",
        }
    }

    pub fn calls_default_audio_device_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Systemstandard",
            InterfaceLanguage::English => "System default",
        }
    }

    pub fn calls_refresh_devices_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Geräte aktualisieren",
            InterfaceLanguage::English => "Refresh devices",
        }
    }

    pub fn calls_health_level_label(&self, level: xbabel_core::NetworkLevel) -> &'static str {
        match (self.interface_language, level) {
            (InterfaceLanguage::German, xbabel_core::NetworkLevel::Good) => "Gut",
            (InterfaceLanguage::German, xbabel_core::NetworkLevel::Poor) => "Schwach",
            (InterfaceLanguage::German, xbabel_core::NetworkLevel::Bad) => "Schlecht",
            (InterfaceLanguage::English, xbabel_core::NetworkLevel::Good) => "Good",
            (InterfaceLanguage::English, xbabel_core::NetworkLevel::Poor) => "Poor",
            (InterfaceLanguage::English, xbabel_core::NetworkLevel::Bad) => "Bad",
        }
    }

    pub fn calls_health_summary(&self, health: &xbabel_core::CallHealth) -> String {
        let level_label = self.calls_health_level_label(health.level);
        let loss_whole = health.packet_loss_tenths_percent / 10;
        let loss_tenths = health.packet_loss_tenths_percent % 10;
        let limitation_suffix =
            if health.cpu_limited || health.limitation == xbabel_core::CallHealthLimitation::Cpu {
                " · CPU"
            } else if health.limitation == xbabel_core::CallHealthLimitation::Bandwidth {
                match self.interface_language {
                    InterfaceLanguage::German => " · Bandbreite",
                    InterfaceLanguage::English => " · Bandwidth",
                }
            } else {
                ""
            };
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Qualität: {level_label} · RTT {} ms · Verlust {loss_whole}.{loss_tenths}%{limitation_suffix}",
                health.round_trip_ms
            ),
            InterfaceLanguage::English => format!(
                "Quality: {level_label} · RTT {} ms · Loss {loss_whole}.{loss_tenths}%{limitation_suffix}",
                health.round_trip_ms
            ),
        }
    }

    pub fn calls_self_view_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Eigene Kamera",
            InterfaceLanguage::English => "You",
        }
    }

    pub fn calls_hangup_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Auflegen",
            InterfaceLanguage::English => "Hang up",
        }
    }

    pub fn calls_video_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Video",
        }
    }

    pub fn personal_call_wave2_unavailable(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Personal-Anruf für {name} ist erst in Welle 2 verfügbar (teams.live.com noch nicht erfasst)"
            ),
            InterfaceLanguage::English => format!(
                "Personal call for {name} is available in Wave 2 (teams.live.com not captured yet)"
            ),
        }
    }

    pub fn neuer_chat_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Neuer Chat",
            InterfaceLanguage::English => "New chat",
        }
    }

    pub fn neuer_chat_cancel_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Abbrechen",
            InterfaceLanguage::English => "Cancel",
        }
    }

    pub fn neuer_chat_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Person suchen …",
            InterfaceLanguage::English => "Search person …",
        }
    }

    pub fn personen_search_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Personen suchen …",
            InterfaceLanguage::English => "Search People …",
        }
    }

    pub fn personen_add_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Hinzufügen",
            InterfaceLanguage::English => "Add",
        }
    }

    pub fn personen_new_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Neu",
            InterfaceLanguage::English => "New",
        }
    }

    pub fn personen_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Speichern",
            InterfaceLanguage::English => "Save",
        }
    }

    pub fn personen_name_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Name",
        }
    }

    pub fn personen_email_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "E-Mail",
            InterfaceLanguage::English => "Email",
        }
    }

    pub fn personen_phone_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Telefon",
            InterfaceLanguage::English => "Phone",
        }
    }

    pub fn personen_edit_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bearbeiten",
            InterfaceLanguage::English => "Edit",
        }
    }

    pub fn personen_remove_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Entfernen",
            InterfaceLanguage::English => "Remove",
        }
    }

    pub fn personen_add_to_source_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zur Quelle",
            InterfaceLanguage::English => "Add to source",
        }
    }

    pub fn personen_reconcile_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Abgleichen",
            InterfaceLanguage::English => "Reconcile",
        }
    }

    pub fn directory_search_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Person suchen oder anrufen …",
            InterfaceLanguage::English => "Search or call a person …",
        }
    }

    pub fn directory_search_empty_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine Person gefunden.",
            InterfaceLanguage::English => "No person found.",
        }
    }

    pub fn calls_back_to_call_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zurück zum Call",
            InterfaceLanguage::English => "Back to Call",
        }
    }

    pub fn calls_session_window_label(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Session-Fenster · {name}"),
            InterfaceLanguage::English => format!("Session window · {name}"),
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn calls_media_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Bild und Ton laufen im Teams-Fenster dieses Kontos. Die Steuerung bleibt hier."
            }
            InterfaceLanguage::English => {
                "Picture and sound run in this account's Teams window. Controls stay here."
            }
        }
    }

    pub fn calls_tiles_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kacheln",
            InterfaceLanguage::English => "Tiles",
        }
    }

    pub fn calls_shared_screen_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Geteilter Bildschirm",
            InterfaceLanguage::English => "Shared screen",
        }
    }

    pub fn calls_share_screen_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bildschirm teilen",
            InterfaceLanguage::English => "Share screen",
        }
    }

    pub fn calls_stop_share_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Freigabe beenden",
            InterfaceLanguage::English => "Stop sharing",
        }
    }

    pub fn calls_share_entire_screen_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gesamten Bildschirm teilen",
            InterfaceLanguage::English => "Share entire screen",
        }
    }

    pub fn calls_share_window_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Fenster teilen",
            InterfaceLanguage::English => "Share a window",
        }
    }

    pub fn calls_local_share_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Eigener Bildschirm",
            InterfaceLanguage::English => "Your screen",
        }
    }

    pub fn calls_hub_media_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Kacheln und geteilter Bildschirm laufen in der Hub-Call-Fläche. Conversation und Channel bleiben daneben lesbar."
            }
            InterfaceLanguage::English => {
                "Tiles and shared screen run on the Hub Call surface. Conversation and Channel stay readable beside it."
            }
        }
    }

    pub fn call_banner_label(&self, state: CallState, name: &str) -> String {
        let outgoing_ringing = state == CallState::Dialing
            && self.call.outgoing_call_progress == Some(xbabel_core::CallProgress::Ringing);
        let state_label = match (self.interface_language, state) {
            (InterfaceLanguage::German, CallState::Dialing) if outgoing_ringing => "klingelt",
            (InterfaceLanguage::English, CallState::Dialing) if outgoing_ringing => "ringing",
            (InterfaceLanguage::German, CallState::RingingIncoming) => "eingehend",
            (InterfaceLanguage::German, CallState::Dialing) => "wählt",
            (InterfaceLanguage::German, CallState::Connected) => "verbunden",
            (InterfaceLanguage::German, CallState::Ended) => "beendet",
            (InterfaceLanguage::English, CallState::RingingIncoming) => "incoming",
            (InterfaceLanguage::English, CallState::Dialing) => "dialing",
            (InterfaceLanguage::English, CallState::Connected) => "connected",
            (InterfaceLanguage::English, CallState::Ended) => "ended",
        };
        format!("Call {state_label} · {name}")
    }

    /// Banner text for the current outgoing **Call** (dialing vs ringing).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn outgoing_call_progress_label(&self) -> String {
        match self.call.call_banner.as_ref() {
            Some(banner) => {
                self.call_banner_label(banner.state, &self.account_display_name(&banner.account_id))
            }
            None => String::new(),
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn presence_label(&self, status: PresenceStatus) -> &'static str {
        match (self.interface_language, status) {
            (InterfaceLanguage::German, PresenceStatus::Available) => "Verfügbar",
            (InterfaceLanguage::German, PresenceStatus::Busy) => "Beschäftigt",
            (InterfaceLanguage::German, PresenceStatus::InCall) => "Im Call",
            (InterfaceLanguage::German, PresenceStatus::Away) => "Abwesend",
            (InterfaceLanguage::German, PresenceStatus::Offline) => "Offline",
            (InterfaceLanguage::English, PresenceStatus::Available) => "Available",
            (InterfaceLanguage::English, PresenceStatus::Busy) => "Busy",
            (InterfaceLanguage::English, PresenceStatus::InCall) => "In Call",
            (InterfaceLanguage::English, PresenceStatus::Away) => "Away",
            (InterfaceLanguage::English, PresenceStatus::Offline) => "Offline",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn hub_with_language(system_language: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language(system_language);
        hub
    }

    #[test]
    fn german_chats_refresh_label_is_chats_aktualisieren() {
        let hub = hub_with_language("de");
        assert_eq!(hub.chats_refresh_label(), "Chats aktualisieren");
    }

    #[test]
    fn switching_to_english_updates_the_chats_refresh_label_immediately() {
        let mut hub = hub_with_language("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.chats_refresh_label(), "Refresh Chats");
    }

    #[test]
    fn english_chat_draft_placeholder_is_message() {
        let hub = hub_with_language("en");
        assert_eq!(hub.chats_draft_placeholder(), "Message");
    }

    #[test]
    fn german_chats_empty_state_is_noch_keine_chats_im_lokalen_cache() {
        let hub = hub_with_language("de");
        assert_eq!(hub.chats_empty_label(), "Noch keine Chats im lokalen Cache");
    }

    #[test]
    fn english_chats_empty_state_is_no_chats_in_the_local_cache_yet() {
        let hub = hub_with_language("en");
        assert_eq!(hub.chats_empty_label(), "No Chats in the local cache yet");
    }

    #[test]
    fn german_chats_send_label_is_senden() {
        let hub = hub_with_language("de");
        assert_eq!(hub.chats_send_label(), "Senden");
    }

    #[test]
    fn english_chats_send_label_is_send() {
        let hub = hub_with_language("en");
        assert_eq!(hub.chats_send_label(), "Send");
    }

    #[test]
    fn german_chats_back_label_is_zurueck() {
        let hub = hub_with_language("de");
        assert_eq!(hub.chats_back_label(), "Zurück");
    }

    #[test]
    fn english_chats_back_label_is_back() {
        let hub = hub_with_language("en");
        assert_eq!(hub.chats_back_label(), "Back");
    }

    #[test]
    fn german_chats_place_call_label_is_anrufen() {
        let hub = hub_with_language("de");
        assert_eq!(hub.chats_place_call_label(), "Anrufen");
    }

    #[test]
    fn english_chats_place_call_label_keeps_call() {
        let hub = hub_with_language("en");
        assert_eq!(hub.chats_place_call_label(), "Call");
    }

    #[test]
    fn german_chats_summarize_label_is_zusammenfassen() {
        let hub = hub_with_language("de");
        assert_eq!(hub.chats_summarize_label(), "Zusammenfassen");
    }

    #[test]
    fn english_chats_summarize_label_is_summarize() {
        let hub = hub_with_language("en");
        assert_eq!(hub.chats_summarize_label(), "Summarize");
    }

    #[test]
    fn german_chats_translate_label_is_uebersetzen() {
        let hub = hub_with_language("de");
        assert_eq!(hub.chats_translate_label(), "Übersetzen");
    }

    #[test]
    fn english_chats_translate_label_is_translate() {
        let hub = hub_with_language("en");
        assert_eq!(hub.chats_translate_label(), "Translate");
    }

    #[test]
    fn chats_heading_keeps_the_product_name_when_language_changes() {
        let mut hub = hub_with_language("de");
        assert_eq!(hub.chats_heading(), "Chats");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.chats_heading(), "Chats");
    }

    #[test]
    fn calls_heading_keeps_the_product_names_when_language_changes() {
        let mut hub = hub_with_language("de");
        assert_eq!(hub.calls_heading(), "Calls & Meetings");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.calls_heading(), "Calls & Meetings");
    }

    #[test]
    fn untitled_chat_keeps_the_product_name_when_language_changes() {
        let mut hub = hub_with_language("de");
        assert_eq!(hub.chats_untitled_label(), "Chat");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.chats_untitled_label(), "Chat");
    }

    #[test]
    fn chats_mails_label_keeps_the_product_name_when_language_changes() {
        let mut hub = hub_with_language("de");
        assert_eq!(hub.chats_mails_label(), "Mails");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.chats_mails_label(), "Mails");
    }

    #[test]
    fn org_session_label_stays_org_when_language_changes() {
        let mut hub = hub_with_language("de");
        assert_eq!(hub.session_kind_label(TeamsAccountKind::Org), "Org");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.session_kind_label(TeamsAccountKind::Org), "Org");
    }

    #[test]
    fn personal_session_label_stays_personal_when_language_changes() {
        let mut hub = hub_with_language("de");
        assert_eq!(
            hub.session_kind_label(TeamsAccountKind::Personal),
            "Personal"
        );
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(
            hub.session_kind_label(TeamsAccountKind::Personal),
            "Personal"
        );
    }

    #[test]
    fn german_calls_empty_state_is_kein_verbundener_call() {
        let hub = hub_with_language("de");
        assert_eq!(hub.calls_empty_label(), "Kein verbundener Call");
    }

    #[test]
    fn switching_to_english_updates_the_calls_empty_label_immediately() {
        let mut hub = hub_with_language("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.calls_empty_label(), "No connected Call");
    }

    #[test]
    fn english_call_banner_and_top_bar_labels_match_english_hub() {
        let hub = hub_with_language("en");
        assert_eq!(hub.calls_accept_audio_label(), "Answer (Audio)");
        assert_eq!(hub.calls_accept_video_label(), "Answer (Video)");
        assert_eq!(hub.calls_unmute_label(), "Unmute");
        assert_eq!(hub.calls_back_to_call_label(), "Back to Call");
    }

    #[test]
    fn german_calls_answer_label_is_annehmen() {
        let hub = hub_with_language("de");
        assert_eq!(hub.calls_answer_label(), "Annehmen");
    }

    #[test]
    fn english_calls_answer_label_is_answer() {
        let hub = hub_with_language("en");
        assert_eq!(hub.calls_answer_label(), "Answer");
    }

    #[test]
    fn german_calls_reject_label_is_ablehnen() {
        let hub = hub_with_language("de");
        assert_eq!(hub.calls_reject_label(), "Ablehnen");
    }

    #[test]
    fn english_calls_reject_label_is_decline() {
        let hub = hub_with_language("en");
        assert_eq!(hub.calls_reject_label(), "Decline");
    }

    #[test]
    fn german_calls_mute_label_is_stumm() {
        let hub = hub_with_language("de");
        assert_eq!(hub.calls_mute_label(), "Stumm");
    }

    #[test]
    fn english_calls_mute_label_is_mute() {
        let hub = hub_with_language("en");
        assert_eq!(hub.calls_mute_label(), "Mute");
    }

    #[test]
    fn german_calls_hangup_label_is_auflegen() {
        let hub = hub_with_language("de");
        assert_eq!(hub.calls_hangup_label(), "Auflegen");
    }

    #[test]
    fn english_calls_hangup_label_is_hang_up() {
        let hub = hub_with_language("en");
        assert_eq!(hub.calls_hangup_label(), "Hang up");
    }

    #[test]
    fn german_calls_session_window_names_the_session_and_account() {
        let hub = hub_with_language("de");
        assert_eq!(
            hub.calls_session_window_label("Ada"),
            "Session-Fenster · Ada"
        );
    }

    #[test]
    fn english_calls_session_window_keeps_session_and_translates_window() {
        let hub = hub_with_language("en");
        assert_eq!(
            hub.calls_session_window_label("Ada"),
            "Session window · Ada"
        );
    }

    #[test]
    fn person_search_catalog_copy_omits_raw_directory_person_token() {
        for lang in ["de", "en"] {
            let hub = hub_with_language(lang);
            assert!(
                !hub.directory_search_placeholder()
                    .contains("DirectoryPerson"),
                "directory_search_placeholder ({lang}) leaked raw DirectoryPerson"
            );
            assert!(
                !hub.directory_search_empty_label()
                    .contains("DirectoryPerson"),
                "directory_search_empty_label ({lang}) leaked raw DirectoryPerson"
            );
            assert!(
                !hub.neuer_chat_placeholder().contains("DirectoryPerson"),
                "neuer_chat_placeholder ({lang}) leaked raw DirectoryPerson"
            );
        }
    }

    #[test]
    fn german_hub_call_surface_names_tiles_and_shared_screen() {
        let hub = hub_with_language("de");
        assert_eq!(hub.calls_tiles_heading(), "Kacheln");
        assert_eq!(hub.calls_shared_screen_heading(), "Geteilter Bildschirm");
        assert_eq!(
            hub.calls_hub_media_hint(),
            "Kacheln und geteilter Bildschirm laufen in der Hub-Call-Fläche. Conversation und Channel bleiben daneben lesbar."
        );
    }

    #[test]
    fn german_calls_media_hint_uses_swiss_spelling() {
        let hub = hub_with_language("de");
        assert_eq!(
            hub.calls_media_hint(),
            "Bild und Ton laufen im Teams-Fenster dieses Kontos. Die Steuerung bleibt hier."
        );
    }

    #[test]
    fn english_calls_media_hint_keeps_the_teams_name() {
        let hub = hub_with_language("en");
        assert_eq!(
            hub.calls_media_hint(),
            "Picture and sound run in this account's Teams window. Controls stay here."
        );
    }

    #[test]
    fn german_call_banner_names_an_incoming_call() {
        let hub = hub_with_language("de");
        assert_eq!(
            hub.call_banner_label(CallState::RingingIncoming, "Ada"),
            "Call eingehend · Ada"
        );
    }

    #[test]
    fn english_call_banner_names_an_incoming_call() {
        let hub = hub_with_language("en");
        assert_eq!(
            hub.call_banner_label(CallState::RingingIncoming, "Ada"),
            "Call incoming · Ada"
        );
    }

    #[test]
    fn german_call_banner_names_a_dialing_call() {
        let hub = hub_with_language("de");
        assert_eq!(
            hub.call_banner_label(CallState::Dialing, "Ada"),
            "Call wählt · Ada"
        );
    }

    #[test]
    fn english_call_banner_names_a_dialing_call() {
        let hub = hub_with_language("en");
        assert_eq!(
            hub.call_banner_label(CallState::Dialing, "Ada"),
            "Call dialing · Ada"
        );
    }

    #[test]
    fn outgoing_ringing_progress_shows_in_german_and_english_banner() {
        let account = AccountId("teams-org".into());
        for (lang, dialing, ringing) in [
            ("de", "Call wählt · teams-org", "Call klingelt · teams-org"),
            ("en", "Call dialing · teams-org", "Call ringing · teams-org"),
        ] {
            let mut hub = hub_with_language(lang);
            hub.apply_call_event(
                account.clone(),
                xbabel_core::CallEvent::State(CallState::Dialing),
            );
            hub.apply_call_event(
                account.clone(),
                xbabel_core::CallEvent::Progress(xbabel_core::CallProgress::Calling),
            );
            assert_eq!(hub.outgoing_call_progress_label(), dialing);
            hub.apply_call_event(
                account.clone(),
                xbabel_core::CallEvent::Progress(xbabel_core::CallProgress::Ringing),
            );
            assert_eq!(hub.outgoing_call_progress_label(), ringing);
        }
    }

    #[test]
    fn german_call_banner_names_a_connected_call() {
        let hub = hub_with_language("de");
        assert_eq!(
            hub.call_banner_label(CallState::Connected, "Ada"),
            "Call verbunden · Ada"
        );
    }

    #[test]
    fn english_call_banner_names_a_connected_call() {
        let hub = hub_with_language("en");
        assert_eq!(
            hub.call_banner_label(CallState::Connected, "Ada"),
            "Call connected · Ada"
        );
    }

    #[test]
    fn german_call_banner_names_an_ended_call() {
        let hub = hub_with_language("de");
        assert_eq!(
            hub.call_banner_label(CallState::Ended, "Ada"),
            "Call beendet · Ada"
        );
    }

    #[test]
    fn english_call_banner_names_an_ended_call() {
        let hub = hub_with_language("en");
        assert_eq!(
            hub.call_banner_label(CallState::Ended, "Ada"),
            "Call ended · Ada"
        );
    }

    #[test]
    fn german_chat_presence_available_is_verfuegbar() {
        let hub = hub_with_language("de");
        assert_eq!(hub.presence_label(PresenceStatus::Available), "Verfügbar");
    }

    #[test]
    fn english_chat_presence_available_is_available() {
        let hub = hub_with_language("en");
        assert_eq!(hub.presence_label(PresenceStatus::Available), "Available");
    }

    #[test]
    fn german_chat_presence_busy_is_beschaeftigt() {
        let hub = hub_with_language("de");
        assert_eq!(hub.presence_label(PresenceStatus::Busy), "Beschäftigt");
    }

    #[test]
    fn english_chat_presence_busy_is_busy() {
        let hub = hub_with_language("en");
        assert_eq!(hub.presence_label(PresenceStatus::Busy), "Busy");
    }

    #[test]
    fn german_chat_presence_in_call_keeps_call() {
        let hub = hub_with_language("de");
        assert_eq!(hub.presence_label(PresenceStatus::InCall), "Im Call");
    }

    #[test]
    fn english_chat_presence_in_call_keeps_call() {
        let hub = hub_with_language("en");
        assert_eq!(hub.presence_label(PresenceStatus::InCall), "In Call");
    }

    #[test]
    fn german_chat_presence_away_is_abwesend() {
        let hub = hub_with_language("de");
        assert_eq!(hub.presence_label(PresenceStatus::Away), "Abwesend");
    }

    #[test]
    fn english_chat_presence_away_is_away() {
        let hub = hub_with_language("en");
        assert_eq!(hub.presence_label(PresenceStatus::Away), "Away");
    }

    #[test]
    fn offline_presence_stays_offline_when_language_changes() {
        let mut hub = hub_with_language("de");
        assert_eq!(hub.presence_label(PresenceStatus::Offline), "Offline");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.presence_label(PresenceStatus::Offline), "Offline");
    }

    #[test]
    fn chats_triage_and_filter_labels_follow_interface_language() {
        let de = hub_with_language("de");
        assert_eq!(de.chats_triage_tab_label(ChatTriageTab::All), "Alle");
        assert_eq!(
            de.chats_triage_tab_label(ChatTriageTab::Unread),
            "Ungelesen"
        );
        assert_eq!(
            de.chats_triage_tab_label(ChatTriageTab::Mentions),
            "@Erwähnt"
        );
        assert_eq!(de.chats_filter_placeholder(), "Chats filtern…");
        assert_eq!(de.chats_navigation_hint_label(), "Navigation");
        assert_eq!(de.chats_navigation_keys(), ("J", "K"));
        assert_eq!(de.chats_empty_filtered_label(), "Keine passenden Chats");
        assert_eq!(
            de.chats_select_conversation_hint(),
            "Conversation auswählen oder J/K drücken"
        );

        let en = hub_with_language("en");
        assert_eq!(en.chats_triage_tab_label(ChatTriageTab::All), "All");
        assert_eq!(en.chats_triage_tab_label(ChatTriageTab::Unread), "Unread");
        assert_eq!(
            en.chats_triage_tab_label(ChatTriageTab::Mentions),
            "@Mentioned"
        );
        assert_eq!(en.chats_filter_placeholder(), "Filter chats…");
        assert_eq!(en.chats_navigation_hint_label(), "Navigation");
        assert_eq!(en.chats_navigation_keys(), ("J", "K"));
        assert_eq!(en.chats_empty_filtered_label(), "No matching chats");
        assert_eq!(
            en.chats_select_conversation_hint(),
            "Select a Conversation or press J/K"
        );
    }
}
