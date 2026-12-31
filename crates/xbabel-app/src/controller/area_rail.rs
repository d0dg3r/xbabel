//! The nine **Hub** areas with icon, name, shortcut and count, for the title-bar overflow.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailIcon {
    Today,
    Calendar,
    Chats,
    Groups,
    Channels,
    Personen,
    Calls,
    Drafts,
    Settings,
}

impl RailIcon {
    /// The Lucide glyph the rail paints. Groups and **Personen** never share one.
    pub fn lucide_icon(self) -> crate::surface::LucideIcon {
        use crate::surface::LucideIcon;
        match self {
            Self::Today => LucideIcon::Sun,
            Self::Calendar => LucideIcon::Calendar,
            Self::Chats => LucideIcon::MessageSquare,
            Self::Groups => LucideIcon::MessagesSquare,
            Self::Channels => LucideIcon::Hash,
            Self::Personen => LucideIcon::Users,
            Self::Calls => LucideIcon::Phone,
            Self::Drafts => LucideIcon::FileText,
            Self::Settings => LucideIcon::Settings,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailEntry {
    pub id: &'static str,
    pub icon: RailIcon,
    pub hover_name: String,
    /// The row paints an icon. The section name is only `hover_name`.
    pub paints_text_label: bool,
    pub section: HubSection,
    /// Global `1`–`9` shortcut keycap shown in the rail hover tooltip.
    pub shortcut_digit: char,
    /// Unread/pending badge count when greater than zero.
    pub unread_count: Option<u32>,
}

impl HubController {
    pub(super) fn rail_hover_name(&self, section: HubSection) -> &'static str {
        match (self.interface_language, section) {
            (InterfaceLanguage::German, HubSection::Today) => "Heute",
            (InterfaceLanguage::English, HubSection::Today) => "Today",
            (InterfaceLanguage::German, HubSection::Calendar) => "Kalender",
            (InterfaceLanguage::English, HubSection::Calendar) => "Calendar",
            (_, HubSection::Chats) => "Chats",
            (InterfaceLanguage::German, HubSection::Groups) => "Gruppen",
            (InterfaceLanguage::English, HubSection::Groups) => "Groups",
            (InterfaceLanguage::German, HubSection::Channels) => "Kanäle",
            (InterfaceLanguage::English, HubSection::Channels) => "Channels",
            (InterfaceLanguage::German, HubSection::Personen) => "Personen",
            (InterfaceLanguage::English, HubSection::Personen) => "People",
            (_, HubSection::Calls) => "Calls",
            (InterfaceLanguage::German, HubSection::Drafts) => "Entwürfe",
            (InterfaceLanguage::English, HubSection::Drafts) => "Drafts",
            (InterfaceLanguage::German, HubSection::Settings) => "Einstellungen",
            (InterfaceLanguage::English, HubSection::Settings) => "Settings",
        }
    }

    pub fn area_rail(&self) -> Vec<RailEntry> {
        let rows_badge = |section| u32::try_from(self.unread_rows_in(section)).unwrap_or(u32::MAX);
        let chats_unread = rows_badge(HubSection::Chats);
        let groups_unread = rows_badge(HubSection::Groups);
        let channels_unread = rows_badge(HubSection::Channels);
        let pending_drafts = self.drafts_badge_count().unwrap_or(0) as u32;
        [
            ("nav-today", RailIcon::Today, HubSection::Today, '1'),
            ("nav-cal", RailIcon::Calendar, HubSection::Calendar, '2'),
            ("nav-chats", RailIcon::Chats, HubSection::Chats, '3'),
            ("nav-groups", RailIcon::Groups, HubSection::Groups, '4'),
            (
                "nav-channels",
                RailIcon::Channels,
                HubSection::Channels,
                '5',
            ),
            (
                "nav-personen",
                RailIcon::Personen,
                HubSection::Personen,
                '6',
            ),
            ("nav-calls", RailIcon::Calls, HubSection::Calls, '7'),
            ("nav-drafts", RailIcon::Drafts, HubSection::Drafts, '8'),
            (
                "nav-settings",
                RailIcon::Settings,
                HubSection::Settings,
                '9',
            ),
        ]
        .into_iter()
        .map(|(id, icon, section, shortcut_digit)| RailEntry {
            id,
            icon,
            hover_name: self.rail_hover_name(section).to_string(),
            paints_text_label: false,
            section,
            shortcut_digit,
            unread_count: match section {
                HubSection::Chats if chats_unread > 0 => Some(chats_unread),
                HubSection::Groups if groups_unread > 0 => Some(groups_unread),
                HubSection::Channels if channels_unread > 0 => Some(channels_unread),
                HubSection::Drafts if pending_drafts > 0 => Some(pending_drafts),
                _ => None,
            },
        })
        .collect()
    }
}
