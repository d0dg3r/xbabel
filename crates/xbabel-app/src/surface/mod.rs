mod avatar;
mod calendar;
mod calendar_month;
mod calendar_span;
mod calendar_time_grid;
mod calls;
mod chrome;
mod controls;
mod conversation;
mod drafts;
mod settings;
mod today;
pub use avatar::*;
pub use calendar::*;
pub use calendar_month::*;
pub use calendar_time_grid::*;
pub use calls::*;
pub use chrome::*;
pub use controls::*;
pub use conversation::*;
pub use drafts::*;
pub use settings::*;
pub use today::*;

/// Active or idle rail item, and the same states of the Context filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationState {
    Active,
    Inactive,
}

/// A chrome color. A wash keeps its alpha, so it is not a solid fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceColor {
    Opaque(u32),
    Wash(u32),
}

/// Neutral obsidian/graphite elevation ladder (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObsidianElevation {
    /// Outer shell frame (topbar + 52px icon rail): `#0A0C0F`.
    ShellCanvas,
    /// Inset workspace canvas (10px radius, 1px hairline border): `#111419`.
    Workspace,
    /// Conversation list, calendar sidebar, context inspector: `#14181F`.
    Panel,
    /// Composer, cards, popovers, code header: `#191E27`.
    Elevated,
    /// Interactive hover surface: `#1E2430`.
    Hover,
    /// Active/selected surface: `#242B38`.
    Active,
    /// Recessed input surface: `#0E1116`.
    Input,
    /// Code block body surface: `#0D1015`.
    CodeBody,
    /// High-opacity popover/modal backdrop: `rgba(15, 18, 24, 0.96)`.
    PopoverBackdrop,
    /// Full-window modal scrim behind the command palette: `rgba(5, 6, 9, 0.72)`.
    ModalScrim,
    /// Subtle translucent wash for topbar/rail chips and hover pills: `rgba(255, 255, 255, 0.05)`.
    SubtleHover,
}

#[allow(dead_code)]
impl ObsidianElevation {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::ShellCanvas => SurfaceColor::Opaque(0x0A_0C_0F),
            Self::Workspace => SurfaceColor::Opaque(0x11_14_19),
            Self::Panel => SurfaceColor::Opaque(0x14_18_1F),
            Self::Elevated => SurfaceColor::Opaque(0x19_1E_27),
            Self::Hover => SurfaceColor::Opaque(0x1E_24_30),
            Self::Active => SurfaceColor::Opaque(0x24_2B_38),
            Self::Input => SurfaceColor::Opaque(0x0E1116),
            Self::CodeBody => SurfaceColor::Opaque(0x0D_10_15),
            Self::PopoverBackdrop => SurfaceColor::Wash(0x0F12_18F5),
            Self::ModalScrim => SurfaceColor::Wash(0x0506_09B8),
            Self::SubtleHover => SurfaceColor::Wash(0xFFFF_FF0D),
        }
    }
}

/// 1px hairline RGBA borders for Obsidian Craft (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObsidianBorder {
    /// `rgba(255, 255, 255, 0.055)`
    Subtle,
    /// `rgba(255, 255, 255, 0.09)`
    Default,
    /// `rgba(255, 255, 255, 0.16)`
    Strong,
}

#[allow(dead_code)]
impl ObsidianBorder {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::Subtle => SurfaceColor::Wash(0xFFFF_FF0E),
            Self::Default => SurfaceColor::Wash(0xFFFF_FF17),
            Self::Strong => SurfaceColor::Wash(0xFFFF_FF29),
        }
    }
}

/// Neutral text hierarchy for Obsidian Craft (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObsidianText {
    /// `#F3F5F8`
    Primary,
    /// `#9BA3B0`
    Secondary,
    /// `#636B78`
    Muted,
}

#[allow(dead_code)]
impl ObsidianText {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::Primary => SurfaceColor::Opaque(0xF3_F5_F8),
            Self::Secondary => SurfaceColor::Opaque(0x9B_A3_B0),
            Self::Muted => SurfaceColor::Opaque(0x63_6B_78),
        }
    }
}

/// Refined Champagne Gold accent roles for Obsidian Craft (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObsidianAccent {
    /// Solid single-commit accent: `#D4A84B`.
    Champagne,
    /// Hover state on Champagne accent: `#E0B65B`.
    ChampagneHover,
    /// High-contrast ink on Champagne fill: `#0A0C0F`.
    OnChampagne,
    /// Quiet selection tint: `rgba(212, 168, 75, 0.13)`.
    Tint,
    /// Subtle wash (e.g. own Pro-Stream message): `rgba(212, 168, 75, 0.045)`.
    SubtleWash,
    /// Accent border: `rgba(212, 168, 75, 0.30)`.
    Border,
}

#[allow(dead_code)]
impl ObsidianAccent {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::Champagne => SurfaceColor::Opaque(0xD4_A8_4B),
            Self::ChampagneHover => SurfaceColor::Opaque(0xE0_B6_5B),
            Self::OnChampagne => SurfaceColor::Opaque(0x0A_0C_0F),
            Self::Tint => SurfaceColor::Wash(0xD4A8_4B21),
            Self::SubtleWash => SurfaceColor::Wash(0xD4A8_4B0B),
            Self::Border => SurfaceColor::Wash(0xD4A8_4B4D),
        }
    }
}

/// Desaturated presence and health status roles for Obsidian Craft (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresenceStatusRole {
    /// `#3FB97C`
    Online,
    /// `#E09F3E`
    Away,
    /// `#E05D5D`
    Busy,
    /// `#58606E`
    Offline,
}

#[allow(dead_code)]
impl PresenceStatusRole {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::Online => SurfaceColor::Opaque(0x3F_B9_7C),
            Self::Away => SurfaceColor::Opaque(0xE0_9F_3E),
            Self::Busy => SurfaceColor::Opaque(0xE0_5D_5D),
            Self::Offline => SurfaceColor::Opaque(0x58_60_6E),
        }
    }
}

/// Obsidian Craft colors for the persistent topbar **Live-Meeting / Call Pill** (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopbarLivePillSurface {
    pub active_bg: SurfaceColor,
    pub active_border: SurfaceColor,
    pub muted_bg: SurfaceColor,
    pub danger_bg: SurfaceColor,
    pub danger_text: SurfaceColor,
    pub hover_wash: SurfaceColor,
}

/// How the shell paints one rail item or one Context filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationPaint {
    pub background: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

/// Chrome the rail and the Context filter are allowed to paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeRole {
    Navy,
    QuietGoldTint,
    Text,
    Muted,
    Card,
    FilledGold,
}

impl ChromeRole {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::Navy => ObsidianElevation::ShellCanvas.color(),
            Self::QuietGoldTint => ObsidianAccent::Tint.color(),
            Self::Text => ObsidianText::Primary.color(),
            Self::Muted => ObsidianText::Secondary.color(),
            Self::Card => ObsidianElevation::Elevated.color(),
            Self::FilledGold => ObsidianAccent::Champagne.color(),
        }
    }
}

fn chrome_color(role: ChromeRole) -> SurfaceColor {
    rail_and_filter_chrome()
        .iter()
        .copied()
        .find(|candidate| *candidate == role)
        .expect("rail and filter chrome")
        .color()
}

/// Type for rail labels and Context filter labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailCopy {
    pub family: &'static str,
    pub weight: u16,
    pub pad_x_px: u16,
    pub pad_y_px: u16,
    pub size_px: u16,
    pub line_px: u16,
}

/// Unified Lucide SVG icon set (1.5px stroke, ISC license) for Obsidian Craft (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LucideIcon {
    Sun,
    Calendar,
    MessageSquare,
    Users,
    Hash,
    Phone,
    FileText,
    Settings,
    Search,
    Video,
    Mic,
    PanelRight,
    Code,
    Paperclip,
    Sparkles,
    Close,
    MicOff,
    VideoOff,
    MonitorUp,
    PhoneOff,
    ChevronUp,
    ChevronDown,
    Signal,
    UserPlus,
    Mail,
    RotateCcw,
    GripVertical,
    Clock,
    CalendarPlus,
    Send,
    DockBottom,
    DockRightTop,
    DockRightBottom,
    Check,
    ArrowLeft,
    ExternalLink,
    Plus,
    ChevronLeft,
    ChevronRight,
    Bell,
    Rss,
    Power,
    RefreshCw,
    Languages,
    PhoneIncoming,
    PhoneOutgoing,
    PhoneMissed,
    LogIn,
    MessagesSquare,
    AudioLines,
    Ellipsis,
}

#[allow(dead_code)]
impl LucideIcon {
    pub fn all() -> [Self; 51] {
        [
            Self::Sun,
            Self::Calendar,
            Self::MessageSquare,
            Self::Users,
            Self::Hash,
            Self::Phone,
            Self::FileText,
            Self::Settings,
            Self::Search,
            Self::Video,
            Self::Mic,
            Self::PanelRight,
            Self::Code,
            Self::Paperclip,
            Self::Sparkles,
            Self::Close,
            Self::MicOff,
            Self::VideoOff,
            Self::MonitorUp,
            Self::PhoneOff,
            Self::ChevronUp,
            Self::ChevronDown,
            Self::Signal,
            Self::UserPlus,
            Self::Mail,
            Self::RotateCcw,
            Self::GripVertical,
            Self::Clock,
            Self::CalendarPlus,
            Self::Send,
            Self::DockBottom,
            Self::DockRightTop,
            Self::DockRightBottom,
            Self::Check,
            Self::ArrowLeft,
            Self::ExternalLink,
            Self::Plus,
            Self::ChevronLeft,
            Self::ChevronRight,
            Self::Bell,
            Self::Rss,
            Self::Power,
            Self::RefreshCw,
            Self::Languages,
            Self::PhoneIncoming,
            Self::PhoneOutgoing,
            Self::PhoneMissed,
            Self::LogIn,
            Self::MessagesSquare,
            Self::AudioLines,
            Self::Ellipsis,
        ]
    }

    pub fn asset_path(self) -> &'static str {
        match self {
            Self::Sun => "icons/lucide/sun.svg",
            Self::Calendar => "icons/lucide/calendar.svg",
            Self::MessageSquare => "icons/lucide/message-square.svg",
            Self::Users => "icons/lucide/users.svg",
            Self::Hash => "icons/lucide/hash.svg",
            Self::Phone => "icons/lucide/phone.svg",
            Self::FileText => "icons/lucide/file-text.svg",
            Self::Settings => "icons/lucide/settings.svg",
            Self::Search => "icons/lucide/search.svg",
            Self::Video => "icons/lucide/video.svg",
            Self::Mic => "icons/lucide/mic.svg",
            Self::PanelRight => "icons/lucide/panel-right.svg",
            Self::Code => "icons/lucide/code.svg",
            Self::Paperclip => "icons/lucide/paperclip.svg",
            Self::Sparkles => "icons/lucide/sparkles.svg",
            Self::Close => "icons/lucide/x.svg",
            Self::MicOff => "icons/lucide/mic-off.svg",
            Self::VideoOff => "icons/lucide/video-off.svg",
            Self::MonitorUp => "icons/lucide/monitor-up.svg",
            Self::PhoneOff => "icons/lucide/phone-off.svg",
            Self::ChevronUp => "icons/lucide/chevron-up.svg",
            Self::ChevronDown => "icons/lucide/chevron-down.svg",
            Self::Signal => "icons/lucide/signal.svg",
            Self::UserPlus => "icons/lucide/user-plus.svg",
            Self::Mail => "icons/lucide/mail.svg",
            Self::RotateCcw => "icons/lucide/rotate-ccw.svg",
            Self::GripVertical => "icons/lucide/grip-vertical.svg",
            Self::Clock => "icons/lucide/clock.svg",
            Self::CalendarPlus => "icons/lucide/calendar-plus.svg",
            Self::Send => "icons/lucide/send.svg",
            Self::DockBottom => "icons/lucide/dock-bottom.svg",
            Self::DockRightTop => "icons/lucide/dock-right-top.svg",
            Self::DockRightBottom => "icons/lucide/dock-right-bottom.svg",
            Self::Check => "icons/lucide/check.svg",
            Self::ArrowLeft => "icons/lucide/arrow-left.svg",
            Self::ExternalLink => "icons/lucide/external-link.svg",
            Self::Plus => "icons/lucide/plus.svg",
            Self::ChevronLeft => "icons/lucide/chevron-left.svg",
            Self::ChevronRight => "icons/lucide/chevron-right.svg",
            Self::Bell => "icons/lucide/bell.svg",
            Self::Rss => "icons/lucide/rss.svg",
            Self::Power => "icons/lucide/power.svg",
            Self::RefreshCw => "icons/lucide/refresh-cw.svg",
            Self::Languages => "icons/lucide/languages.svg",
            Self::PhoneIncoming => "icons/lucide/phone-incoming.svg",
            Self::PhoneOutgoing => "icons/lucide/phone-outgoing.svg",
            Self::PhoneMissed => "icons/lucide/phone-missed.svg",
            Self::LogIn => "icons/lucide/log-in.svg",
            Self::MessagesSquare => "icons/lucide/messages-square.svg",
            Self::AudioLines => "icons/lucide/audio-lines.svg",
            Self::Ellipsis => "icons/lucide/ellipsis.svg",
        }
    }

    pub fn svg_str(self) -> &'static str {
        match self {
            Self::Sun => include_str!("../../../../assets/icons/lucide/sun.svg"),
            Self::Calendar => include_str!("../../../../assets/icons/lucide/calendar.svg"),
            Self::MessageSquare => {
                include_str!("../../../../assets/icons/lucide/message-square.svg")
            }
            Self::Users => include_str!("../../../../assets/icons/lucide/users.svg"),
            Self::Hash => include_str!("../../../../assets/icons/lucide/hash.svg"),
            Self::Phone => include_str!("../../../../assets/icons/lucide/phone.svg"),
            Self::FileText => include_str!("../../../../assets/icons/lucide/file-text.svg"),
            Self::Settings => include_str!("../../../../assets/icons/lucide/settings.svg"),
            Self::Search => include_str!("../../../../assets/icons/lucide/search.svg"),
            Self::Video => include_str!("../../../../assets/icons/lucide/video.svg"),
            Self::Mic => include_str!("../../../../assets/icons/lucide/mic.svg"),
            Self::PanelRight => include_str!("../../../../assets/icons/lucide/panel-right.svg"),
            Self::Code => include_str!("../../../../assets/icons/lucide/code.svg"),
            Self::Paperclip => include_str!("../../../../assets/icons/lucide/paperclip.svg"),
            Self::Sparkles => include_str!("../../../../assets/icons/lucide/sparkles.svg"),
            Self::Close => include_str!("../../../../assets/icons/lucide/x.svg"),
            Self::MicOff => include_str!("../../../../assets/icons/lucide/mic-off.svg"),
            Self::VideoOff => include_str!("../../../../assets/icons/lucide/video-off.svg"),
            Self::MonitorUp => include_str!("../../../../assets/icons/lucide/monitor-up.svg"),
            Self::PhoneOff => include_str!("../../../../assets/icons/lucide/phone-off.svg"),
            Self::ChevronUp => include_str!("../../../../assets/icons/lucide/chevron-up.svg"),
            Self::ChevronDown => include_str!("../../../../assets/icons/lucide/chevron-down.svg"),
            Self::Signal => include_str!("../../../../assets/icons/lucide/signal.svg"),
            Self::UserPlus => include_str!("../../../../assets/icons/lucide/user-plus.svg"),
            Self::Mail => include_str!("../../../../assets/icons/lucide/mail.svg"),
            Self::RotateCcw => include_str!("../../../../assets/icons/lucide/rotate-ccw.svg"),
            Self::GripVertical => include_str!("../../../../assets/icons/lucide/grip-vertical.svg"),
            Self::Clock => include_str!("../../../../assets/icons/lucide/clock.svg"),
            Self::CalendarPlus => include_str!("../../../../assets/icons/lucide/calendar-plus.svg"),
            Self::Send => include_str!("../../../../assets/icons/lucide/send.svg"),
            Self::DockBottom => include_str!("../../../../assets/icons/lucide/dock-bottom.svg"),
            Self::DockRightTop => {
                include_str!("../../../../assets/icons/lucide/dock-right-top.svg")
            }
            Self::DockRightBottom => {
                include_str!("../../../../assets/icons/lucide/dock-right-bottom.svg")
            }
            Self::Check => include_str!("../../../../assets/icons/lucide/check.svg"),
            Self::ArrowLeft => include_str!("../../../../assets/icons/lucide/arrow-left.svg"),
            Self::ExternalLink => include_str!("../../../../assets/icons/lucide/external-link.svg"),
            Self::Plus => include_str!("../../../../assets/icons/lucide/plus.svg"),
            Self::ChevronLeft => include_str!("../../../../assets/icons/lucide/chevron-left.svg"),
            Self::ChevronRight => include_str!("../../../../assets/icons/lucide/chevron-right.svg"),
            Self::Bell => include_str!("../../../../assets/icons/lucide/bell.svg"),
            Self::Rss => include_str!("../../../../assets/icons/lucide/rss.svg"),
            Self::Power => include_str!("../../../../assets/icons/lucide/power.svg"),
            Self::RefreshCw => include_str!("../../../../assets/icons/lucide/refresh-cw.svg"),
            Self::Languages => include_str!("../../../../assets/icons/lucide/languages.svg"),
            Self::PhoneIncoming => {
                include_str!("../../../../assets/icons/lucide/phone-incoming.svg")
            }
            Self::PhoneOutgoing => {
                include_str!("../../../../assets/icons/lucide/phone-outgoing.svg")
            }
            Self::PhoneMissed => include_str!("../../../../assets/icons/lucide/phone-missed.svg"),
            Self::LogIn => include_str!("../../../../assets/icons/lucide/log-in.svg"),
            Self::MessagesSquare => {
                include_str!("../../../../assets/icons/lucide/messages-square.svg")
            }
            Self::AudioLines => include_str!("../../../../assets/icons/lucide/audio-lines.svg"),
            Self::Ellipsis => include_str!("../../../../assets/icons/lucide/ellipsis.svg"),
        }
    }

    pub fn svg_bytes(self) -> &'static [u8] {
        self.svg_str().as_bytes()
    }
}

/// 15px **Provider** micro-icon descriptor anchored to an avatar corner (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderMicroIcon {
    pub code: &'static str,
    pub accent: SurfaceColor,
    pub size_px: u16,
}

/// Chats, the person sheet opened from a participant, and Calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellPage {
    Chats,
    PersonSheet,
    Calls,
}

/// Inter steps the shell paints. Title is Semibold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellStep {
    Title,
    Body,
    Meta,
}

/// One Inter step the shell can paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeFace {
    pub family: &'static str,
    pub weight: u16,
    pub size_px: u16,
    pub muted: bool,
    pub color: SurfaceColor,
}

fn calendar_role(role: ChromeRole) -> SurfaceColor {
    calendar_chrome()
        .iter()
        .copied()
        .find(|candidate| *candidate == role)
        .expect("calendar chrome")
        .color()
}

/// The one filled control. Every other calendar action stays text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarAction {
    CommitOrEnter,
    Secondary,
}

/// Obsidian Craft calendar event card paint: desaturated source-tinted fill + 3px left bar (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarEventCardPaint {
    pub left_bar_width_px: u16,
    pub left_bar_color: SurfaceColor,
    pub fill: SurfaceColor,
    pub border: SurfaceColor,
    pub title_color: SurfaceColor,
    pub time_color: SurfaceColor,
    pub time_font_family: &'static str,
}

/// Gold line on today. The line is not a filled gold button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayLinePaint {
    pub color: SurfaceColor,
    pub fill: Option<SurfaceColor>,
}

/// Obsidian Craft Calendar pane, grid, and current-time line roles (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarObsidianSurface {
    pub sidebar_bg: SurfaceColor,
    pub cell_bg: SurfaceColor,
    pub out_of_month_bg: SurfaceColor,
    pub grid_border: SurfaceColor,
    pub card_border: SurfaceColor,
    pub now_line_color: SurfaceColor,
    pub now_line_height_px: u16,
    pub mono_font_family: &'static str,
}

/// Chrome for one of those pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageShell {
    pub header_count: u8,
    pub header: TypeFace,
    pub steps: [ShellStep; 3],
    pub card: SurfaceColor,
}

/// An action on Chats, the person sheet, or Calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellAction {
    Send,
    PlaceCall,
    Refresh,
    Summarize,
    Translate,
    OpenPerson,
    Back,
    Answer,
    Reject,
    Mute,
    Hangup,
    ClosePerson,
}

/// How one of those actions is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShellActionPaint {
    pub action: ShellAction,
    pub background: Option<SurfaceColor>,
    pub text: SurfaceColor,
    pub hover: Option<SurfaceColor>,
}

/// The chat thread stays a stack of lines. This pass does not put it on a card.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscriptLayout {
    pub stacked_lines: bool,
    pub line_background: Option<SurfaceColor>,
    /// Readable transcript column width (Variant B content max-measure).
    pub content_max_measure_px: u16,
}

/// Whose message the column is painting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageSide {
    Own,
    Other,
}

/// Background of one message. The own wash is not a filled button.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageBubblePaint {
    pub background: SurfaceColor,
}

/// How the code card is painted.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeBlockCardPaint {
    pub surface: SurfaceColor,
    pub source_family: &'static str,
    pub syntax_colors: &'static [SurfaceColor],
    pub copy_fill: Option<SurfaceColor>,
    pub copy_text: SurfaceColor,
}

/// Muted syntax colors. Not gold, warning, or error.
const CODE_SYNTAX: &[SurfaceColor] = &[
    SurfaceColor::Opaque(0x93_C5_FD),
    SurfaceColor::Opaque(0x86_EF_AC),
    SurfaceColor::Opaque(0x94_A3_B8),
];

/// One painted piece of a **CodeBlock** source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeSyntaxSpan {
    pub text: String,
    pub color: Option<SurfaceColor>,
}

/// An action drawn in the message column. A commit or enter is not one of these.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageColumnAction {
    Other,
}

/// Warning and error mark the state. They are not a filled button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusRole {
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusPaint {
    pub color: SurfaceColor,
    pub button_background: Option<SurfaceColor>,
}

/// Obsidian Craft desaturated status banner wash + border + ink (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusBannerPaint {
    pub background: SurfaceColor,
    pub border: SurfaceColor,
    pub text: SurfaceColor,
}

/// One Inter step. The page header is the title step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypePaint {
    pub family: &'static str,
    pub weight: u16,
    pub size_px: u16,
    pub color: SurfaceColor,
}

/// Body and meta. The page header stays `today_page_header`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeStep {
    Body,
    Meta,
}

/// Obsidian Craft **Today** section elevation, hairline borders, and agenda bar roles (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayObsidianSurface {
    pub hero_bg: SurfaceColor,
    pub card_bg: SurfaceColor,
    pub elevated_bg: SurfaceColor,
    pub card_border: SurfaceColor,
    pub hero_border: SurfaceColor,
    pub agenda_bar_width_px: u16,
    pub time_font_family: &'static str,
}

/// Obsidian Craft four-state **Today** Hero Slot surface tokens and compact empty height (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayHeroSlotSurface {
    pub empty_height_px: u16,
    pub empty_bg: SurfaceColor,
    pub empty_border: SurfaceColor,
    pub empty_check_color: SurfaceColor,
    pub event_bg: SurfaceColor,
    pub event_border: SurfaceColor,
    pub event_badge_bg: SurfaceColor,
    pub event_badge_text: SurfaceColor,
    pub live_bg: SurfaceColor,
    pub live_border: SurfaceColor,
    pub live_dot: SurfaceColor,
    pub muted_bg: SurfaceColor,
    pub danger_bg: SurfaceColor,
    pub danger_text: SurfaceColor,
}

/// Obsidian Craft **Today** temporal agenda and inline inspector surface tokens (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayAgendaSurface {
    pub panel_bg: SurfaceColor,
    pub panel_border: SurfaceColor,
    pub row_bg: SurfaceColor,
    pub row_hover_bg: SurfaceColor,
    pub row_border: SurfaceColor,
    pub now_bg: SurfaceColor,
    pub now_border: SurfaceColor,
    pub now_badge_bg: SurfaceColor,
    pub now_badge_text: SurfaceColor,
    pub inspector_bg: SurfaceColor,
    pub inspector_border: SurfaceColor,
    pub past_opacity_percent: u8,
    pub past_hover_opacity_percent: u8,
}

/// Obsidian Craft **Today** unread column and drafts card surface tokens (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayUnreadSurface {
    pub panel_bg: SurfaceColor,
    pub panel_border: SurfaceColor,
    pub row_bg: SurfaceColor,
    pub row_hover_bg: SurfaceColor,
    pub row_border: SurfaceColor,
    pub avatar_bg: SurfaceColor,
    pub avatar_border: SurfaceColor,
    pub count_pill_bg: SurfaceColor,
    pub count_pill_border: SurfaceColor,
    pub count_pill_text: SurfaceColor,
    pub muted_pill_bg: SurfaceColor,
    pub muted_pill_border: SurfaceColor,
    pub muted_pill_text: SurfaceColor,
}

/// An action on Today. Only a commit or enter may take the filled gold role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TodayAction {
    CommitOrEnter,
    Other,
}

/// How one Today action is painted. No fill means text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionPaint {
    pub fill: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

/// Slot, then agenda, in the main column. Unread stays beside them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TodayRegion {
    Slot,
    Agenda,
    Unread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayArrangement {
    pub main: [TodayRegion; 2],
    pub beside: TodayRegion,
}

/// One Inter step on the Drafts shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeRole {
    pub family: &'static str,
    pub weight: u16,
    pub size_px: u16,
    pub color: SurfaceColor,
}

/// Whether Drafts has an action that commits or enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftsFront {
    Enter,
    Idle,
}

/// A button on the Drafts shell. No fill means a text action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionRole {
    pub fill: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

/// Chrome the Drafts page asks the surface system to paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftsShell {
    pub page_header: TypeRole,
    pub body: TypeRole,
    pub meta: TypeRole,
    pub card: SurfaceColor,
    pub filled_gold: Option<ActionRole>,
    pub secondary: ActionRole,
}

/// Obsidian Craft **DraftProposal** master-detail elevation & hairline border roles (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftsObsidianSurface {
    pub list_panel_bg: SurfaceColor,
    pub preview_card_bg: SurfaceColor,
    pub border_subtle: SurfaceColor,
    pub border_default: SurfaceColor,
}

/// Obsidian Craft **Settings** navigation, canvas, and hairline border roles (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsObsidianSurface {
    pub nav_panel_bg: SurfaceColor,
    pub detail_canvas_bg: SurfaceColor,
    pub card_bg: SurfaceColor,
    pub border_subtle: SurfaceColor,
    pub border_default: SurfaceColor,
    pub active_tint: SurfaceColor,
    pub active_border: SurfaceColor,
}

/// Obsidian Craft toggle switch paint for **Settings** (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsSwitchPaint {
    pub track_bg: SurfaceColor,
    pub thumb_bg: SurfaceColor,
    pub border: SurfaceColor,
}

/// How one Settings action is painted. Filled gold is only the commit or enter action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsAction {
    CommitOrEnter,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonPaint {
    pub background: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsStatus {
    Warning,
    Error,
}

/// Which settings page the shell is painting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsSurfacePage {
    AccountStudio,
    Devices,
    Studio,
}

/// Flat page, account master-detail, or a studio card page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPageArrangement {
    MasterDetail,
    Flat,
    Studio,
}

/// An editor, a sheet, or the command palette covering the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrontCover {
    Editor,
    Sheet,
    CommandPalette,
}

/// What is in front. Only that surface may show a filled gold button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrontSurface {
    Section,
    Cover(FrontCover),
}

/// Whether the front surface has an action that commits or enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commit {
    Present,
    Absent,
}

/// The MeetingStage stays the provider's page. This system does not skin it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeetingStageSurface {
    pub provider_page: bool,
    pub hub_card: Option<SurfaceColor>,
}

/// Command palette, stage bar, and reminder banner share the section roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellChrome {
    CommandPalette,
    StageBar,
    ReminderBanner,
}

/// Type, card, and button roles for one of those chrome pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChromeFace {
    pub title: TypeRole,
    pub body: TypeRole,
    pub meta: TypeRole,
    pub card: SurfaceColor,
    pub button: ActionRole,
}

/// Inset Workspace shell frame geometry tokens (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InsetWorkspaceGeometry {
    pub topbar_height_px: u16,
    pub rail_width_px: u16,
    pub workspace_radius_px: u16,
    pub active_rail_indicator_width_px: u16,
    pub workspace_inset_right_px: u16,
    pub workspace_inset_bottom_px: u16,
}

/// Obsidian Craft **Chats** left list pane tokens (ADR-0025; `spikes/hub-premium-ui`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatListPaneGeometry {
    pub width_px: u16,
    pub panel_bg: SurfaceColor,
    pub selected_row_bg: SurfaceColor,
    pub selected_indicator_width_px: u16,
    pub selected_indicator_color: SurfaceColor,
    pub unread_dot_size_px: u16,
    pub unread_dot_color: SurfaceColor,
    pub avatar_size_px: u16,
    pub provider_micro_badge_size_px: u16,
    pub presence_dot_size_px: u16,
    pub timestamp_font_family: &'static str,
}

/// Obsidian Craft left-aligned **Pro-Stream** transcript geometry (ADR-0025; `spikes/hub-premium-ui`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProStreamLayout {
    pub left_aligned: bool,
    pub max_measure_px: u16,
    pub canvas_bg: SurfaceColor,
    pub gutter_width_px: u16,
    pub row_gap_px: u16,
    pub grouped_pad_top_px: u16,
    pub grouped_pad_bottom_px: u16,
    pub avatar_size_px: u16,
    pub timestamp_font_family: &'static str,
}

/// Obsidian Craft **Pro-Stream** row paint for own vs peer messages (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProStreamMessagePaint {
    pub background: Option<SurfaceColor>,
    pub accent_bar_width_px: u16,
    pub accent_bar_color: Option<SurfaceColor>,
    pub author_color: SurfaceColor,
    pub body_color: SurfaceColor,
    pub timestamp_color: SurfaceColor,
}

/// Obsidian Craft **CodeBlock** card roles (`#0D1015` body, `#191E27` header, `JetBrains Mono`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProStreamCodeCardPaint {
    pub body_bg: SurfaceColor,
    pub header_bg: SurfaceColor,
    pub border: SurfaceColor,
    pub header_divider: SurfaceColor,
    pub source_family: &'static str,
    pub language_color: SurfaceColor,
    pub copy_text: SurfaceColor,
    pub copied_text: SurfaceColor,
    pub syntax_colors: &'static [SurfaceColor],
}

/// Obsidian Craft elevated composer and inline **Babelfish** draft banner roles (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComposerSurfacePaint {
    pub background: SurfaceColor,
    pub border: SurfaceColor,
    pub focus_ring: Option<SurfaceColor>,
    pub identity_divider: SurfaceColor,
    pub identity_text: SurfaceColor,
    pub identity_account_text: SurfaceColor,
    pub send_fill: SurfaceColor,
    pub send_text: SurfaceColor,
    pub draft_banner_bg: SurfaceColor,
    pub draft_banner_border: SurfaceColor,
    pub draft_badge_bg: SurfaceColor,
    pub draft_badge_text: SurfaceColor,
}

/// Obsidian Craft right **Context Inspector** pane geometry & card roles (ADR-0025; `spikes/hub-premium-ui`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextInspectorSurface {
    pub width_px: u16,
    pub panel_bg: SurfaceColor,
    pub card_bg: SurfaceColor,
    pub card_hover_bg: SurfaceColor,
    pub border_left: SurfaceColor,
    pub card_border: SurfaceColor,
    pub card_hover_border: SurfaceColor,
    pub header_height_px: u16,
    pub avatar_size_px: u16,
    pub event_bar_width_px: u16,
    pub default_event_bar_color: SurfaceColor,
    pub mono_font_family: &'static str,
}

/// The title bar's leading cluster is not forced to the icon-rail width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleBarLeadingCluster {
    pub forced_width_px: Option<u16>,
}

/// Variant B shell column widths and shared insets (ADR-0020; `spikes/hub-shell-layout`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShellGeometry {
    pub rail_width_px: u16,
    pub inspector_width_px: u16,
    pub drafts_list_width_px: u16,
    pub calls_side_width_px: u16,
    pub content_max_measure_px: u16,
    /// Week/month grid day column readability floor (logical px).
    pub calendar_column_min_width_px: u16,
    pub pad_px: u16,
    pub gap_px: u16,
}

/// Whether a Hub stage interior fills the workspace or honours content max-measure.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageLayoutMode {
    Fill,
    MaxMeasure,
}

/// Hub stage surfaces named in the fill-vs-measure policy (ADR-0020).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HubStageSurface {
    Shell,
    DraftProposalDrafts,
    CallsIdle,
    ChatLikeReading,
}

/// Main-column regions on idle Calls (directory search above empty state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallsIdleMainRegion {
    DirectorySearch,
    EmptyState,
}

/// Idle Calls cockpit geometry: side column token, centred main max-measure stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallsIdleArrangement {
    pub side_width_px: u16,
    pub main_max_measure_px: u16,
    pub main_stack: [CallsIdleMainRegion; 2],
    pub stage_layout: StageLayoutMode,
    pub main_column_layout: StageLayoutMode,
}

/// Obsidian Craft **Calls** idle side-column & live cinema-dark cockpit surface roles (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallsObsidianSurface {
    pub side_panel_bg: SurfaceColor,
    pub stage_bg: SurfaceColor,
    pub tile_bg: SurfaceColor,
    pub card_bg: SurfaceColor,
    pub floating_dock_bg: SurfaceColor,
    pub overlay_chip_bg: SurfaceColor,
    pub selected_row_bg: SurfaceColor,
    pub border_subtle: SurfaceColor,
    pub border_default: SurfaceColor,
    pub active_border: SurfaceColor,
    pub header_height_px: u16,
    pub timer_font_family: &'static str,
}

/// Obsidian-glass Floating Control Dock surface tokens anchored bottom-center inside `#call-media-stage`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallControlDockSurface {
    pub dock_bg: SurfaceColor,
    pub dock_hover_bg: SurfaceColor,
    pub dock_border: SurfaceColor,
    pub dock_hover_border: SurfaceColor,
    pub divider: SurfaceColor,
    pub button_hover_bg: SurfaceColor,
    pub muted_bg: SurfaceColor,
    pub muted_border: SurfaceColor,
    pub muted_icon: SurfaceColor,
    pub share_active_bg: SurfaceColor,
    pub share_active_border: SurfaceColor,
    pub share_live_dot: SurfaceColor,
    pub hangup_bg: SurfaceColor,
    pub hangup_hover_bg: SurfaceColor,
    pub hangup_icon: SurfaceColor,
    pub idle_opacity: f32,
}

/// Hard minimum Hub window size (v1; no icon-rail collapse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinWindowSize {
    pub width_px: u16,
    pub height_px: u16,
}

/// Vertical overflow ownership for a Hub shell region (ADR-0021).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerticalScrollOwnership {
    Never,
    OwnScrollbar,
}

/// Fixed chrome that must not scroll with stage content.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellChromeScrollRegion {
    HubRail,
    Titlebar,
    SettingsAreaNavigation,
    StageHeader,
}

/// Multi-column content panes that each own vertical overflow.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentPaneScrollRegion {
    SettingsMaster,
    SettingsDetail,
    DraftProposalDraftsList,
    DraftProposalDraftsPreview,
    CallsSide,
    CallsCompanion,
}

/// Rejected scroll policies (spike Variants B and C).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectedScrollPolicy {
    StageUnityScroll,
    MasterClipWithoutScrollbar,
}

/// Active rail icon uses the quiet gold tint. It is not the filled gold role.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconRailPaint {
    pub tint: Option<SurfaceColor>,
    pub card: Option<SurfaceColor>,
}

#[cfg(test)]
mod tests;
