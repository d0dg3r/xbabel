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

/// Map a domain **PresenceStatus** to its canonical Obsidian Craft status color (ADR-0025).
pub fn presence_status_color(status: xbabel_core::PresenceStatus) -> SurfaceColor {
    let role = match status {
        xbabel_core::PresenceStatus::Available => PresenceStatusRole::Online,
        xbabel_core::PresenceStatus::Away => PresenceStatusRole::Away,
        xbabel_core::PresenceStatus::Busy | xbabel_core::PresenceStatus::InCall => {
            PresenceStatusRole::Busy
        }
        xbabel_core::PresenceStatus::Offline => PresenceStatusRole::Offline,
    };
    role.color()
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

pub fn topbar_live_pill_surface() -> TopbarLivePillSurface {
    TopbarLivePillSurface {
        active_bg: SurfaceColor::Wash(0x3FB9_7C1A),
        active_border: SurfaceColor::Wash(0x3FB9_7C52),
        muted_bg: SurfaceColor::Wash(0xE05D_5D24),
        danger_bg: SurfaceColor::Wash(0xE05D_5D2E),
        danger_text: SurfaceColor::Opaque(0xF5_7C_7C),
        hover_wash: SurfaceColor::Wash(0xFFFF_FF14),
    }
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

pub fn rail_and_filter_chrome() -> &'static [ChromeRole] {
    &[
        ChromeRole::Navy,
        ChromeRole::QuietGoldTint,
        ChromeRole::Text,
    ]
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

pub fn inter_regular() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/Inter-Regular.ttf")
}

pub fn inter_medium() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/Inter-Medium.ttf")
}

pub fn inter_semibold() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf")
}

pub fn jetbrains_mono_regular() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf")
}

pub fn jetbrains_mono_medium() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/JetBrainsMono-Medium.ttf")
}

/// All bundled Obsidian Craft font faces loaded at GPUI startup (ADR-0025).
pub fn bundled_fonts() -> [&'static [u8]; 5] {
    [
        inter_regular(),
        inter_medium(),
        inter_semibold(),
        jetbrains_mono_regular(),
        jetbrains_mono_medium(),
    ]
}

/// Ships beside the face. The shell loads the bytes; this text is the license.
#[allow(dead_code)]
pub fn inter_license() -> &'static str {
    include_str!("../../../assets/fonts/LICENSE.txt")
}

/// SIL Open Font License for bundled JetBrains Mono faces.
#[allow(dead_code)]
pub fn jetbrains_mono_license() -> &'static str {
    include_str!("../../../assets/fonts/JETBRAINS_MONO_LICENSE.txt")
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
}

#[allow(dead_code)]
impl LucideIcon {
    pub fn all() -> [Self; 37] {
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
        }
    }

    pub fn svg_str(self) -> &'static str {
        match self {
            Self::Sun => include_str!("../../../assets/icons/lucide/sun.svg"),
            Self::Calendar => include_str!("../../../assets/icons/lucide/calendar.svg"),
            Self::MessageSquare => include_str!("../../../assets/icons/lucide/message-square.svg"),
            Self::Users => include_str!("../../../assets/icons/lucide/users.svg"),
            Self::Hash => include_str!("../../../assets/icons/lucide/hash.svg"),
            Self::Phone => include_str!("../../../assets/icons/lucide/phone.svg"),
            Self::FileText => include_str!("../../../assets/icons/lucide/file-text.svg"),
            Self::Settings => include_str!("../../../assets/icons/lucide/settings.svg"),
            Self::Search => include_str!("../../../assets/icons/lucide/search.svg"),
            Self::Video => include_str!("../../../assets/icons/lucide/video.svg"),
            Self::Mic => include_str!("../../../assets/icons/lucide/mic.svg"),
            Self::PanelRight => include_str!("../../../assets/icons/lucide/panel-right.svg"),
            Self::Code => include_str!("../../../assets/icons/lucide/code.svg"),
            Self::Paperclip => include_str!("../../../assets/icons/lucide/paperclip.svg"),
            Self::Sparkles => include_str!("../../../assets/icons/lucide/sparkles.svg"),
            Self::Close => include_str!("../../../assets/icons/lucide/x.svg"),
            Self::MicOff => include_str!("../../../assets/icons/lucide/mic-off.svg"),
            Self::VideoOff => include_str!("../../../assets/icons/lucide/video-off.svg"),
            Self::MonitorUp => include_str!("../../../assets/icons/lucide/monitor-up.svg"),
            Self::PhoneOff => include_str!("../../../assets/icons/lucide/phone-off.svg"),
            Self::ChevronUp => include_str!("../../../assets/icons/lucide/chevron-up.svg"),
            Self::ChevronDown => include_str!("../../../assets/icons/lucide/chevron-down.svg"),
            Self::Signal => include_str!("../../../assets/icons/lucide/signal.svg"),
            Self::UserPlus => include_str!("../../../assets/icons/lucide/user-plus.svg"),
            Self::Mail => include_str!("../../../assets/icons/lucide/mail.svg"),
            Self::RotateCcw => include_str!("../../../assets/icons/lucide/rotate-ccw.svg"),
            Self::GripVertical => include_str!("../../../assets/icons/lucide/grip-vertical.svg"),
            Self::Clock => include_str!("../../../assets/icons/lucide/clock.svg"),
            Self::CalendarPlus => include_str!("../../../assets/icons/lucide/calendar-plus.svg"),
            Self::Send => include_str!("../../../assets/icons/lucide/send.svg"),
            Self::DockBottom => include_str!("../../../assets/icons/lucide/dock-bottom.svg"),
            Self::DockRightTop => include_str!("../../../assets/icons/lucide/dock-right-top.svg"),
            Self::DockRightBottom => {
                include_str!("../../../assets/icons/lucide/dock-right-bottom.svg")
            }
            Self::Check => include_str!("../../../assets/icons/lucide/check.svg"),
            Self::ArrowLeft => include_str!("../../../assets/icons/lucide/arrow-left.svg"),
            Self::ExternalLink => include_str!("../../../assets/icons/lucide/external-link.svg"),
            Self::Plus => include_str!("../../../assets/icons/lucide/plus.svg"),
        }
    }

    pub fn svg_bytes(self) -> &'static [u8] {
        self.svg_str().as_bytes()
    }
}

/// ISC License notice shipped with bundled Lucide SVG icons.
#[allow(dead_code)]
pub fn lucide_license() -> &'static str {
    include_str!("../../../assets/icons/lucide/LICENSE.txt")
}

/// 15px **Provider** micro-icon descriptor anchored to an avatar corner (ADR-0025).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderMicroIcon {
    pub code: &'static str,
    pub accent: SurfaceColor,
    pub size_px: u16,
}

#[allow(dead_code)]
pub fn provider_micro_icon(kind: &xbabel_core::ProviderKind) -> ProviderMicroIcon {
    use xbabel_core::ProviderKind;
    let (code, accent) = match kind {
        ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal => {
            ("T", SurfaceColor::Opaque(0x8C_9B_F0))
        }
        ProviderKind::Slack => ("S", SurfaceColor::Opaque(0xD9_8A_A8)),
        ProviderKind::Matrix => ("M", SurfaceColor::Opaque(0x7C_C7_A4)),
        ProviderKind::NextcloudTalk => ("N", SurfaceColor::Opaque(0x78_B7_E6)),
        ProviderKind::Sip => ("P", ObsidianAccent::Champagne.color()),
        ProviderKind::Jitsi => ("J", SurfaceColor::Opaque(0x78_B7_E6)),
        ProviderKind::GoogleMeet => ("G", SurfaceColor::Opaque(0x7C_C7_A4)),
        ProviderKind::Zoom => ("Z", SurfaceColor::Opaque(0x5B_8D_EF)),
        ProviderKind::BigBlueButton => ("B", SurfaceColor::Opaque(0x8C_9B_F0)),
        ProviderKind::ExternalPlugin(_) => ("E", ObsidianText::Secondary.color()),
    };
    ProviderMicroIcon {
        code,
        accent,
        size_px: 15,
    }
}

pub fn rail_and_filter_copy() -> RailCopy {
    RailCopy {
        family: "Inter",
        weight: 400,
        pad_x_px: 8,
        pad_y_px: 4,
        size_px: 13,
        line_px: 18,
    }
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

pub fn calendar_page_header() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 600,
        size_px: 20,
        color: chrome_color(ChromeRole::Text),
    }
}

pub fn calendar_body() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 400,
        size_px: 14,
        color: chrome_color(ChromeRole::Text),
    }
}

pub fn calendar_meta() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 400,
        size_px: 12,
        color: calendar_role(ChromeRole::Muted),
    }
}

/// Day, week, and month use the same quiet tint as the rail.
pub fn calendar_view(state: NavigationState) -> NavigationPaint {
    navigation(state)
}

pub fn calendar_card() -> SurfaceColor {
    calendar_role(ChromeRole::Card)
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

pub fn calendar_action(action: CalendarAction) -> ActionPaint {
    match action {
        CalendarAction::CommitOrEnter => ActionPaint {
            fill: Some(calendar_role(ChromeRole::FilledGold)),
            text: calendar_role(ChromeRole::Navy),
        },
        CalendarAction::Secondary => ActionPaint {
            fill: None,
            text: calendar_role(ChromeRole::Text),
        },
    }
}

pub fn shell_type(step: ShellStep) -> TypeFace {
    let size_px = match step {
        ShellStep::Title => 20,
        ShellStep::Body => 14,
        ShellStep::Meta => 12,
    };
    shell_type_px(step, size_px)
}

/// Inter step at a **HubTextSize** the controller already chose.
pub fn shell_type_px(step: ShellStep, size_px: u16) -> TypeFace {
    let ink = ObsidianText::Primary.color();
    match step {
        ShellStep::Title => TypeFace {
            family: "Inter",
            weight: 600,
            size_px,
            muted: false,
            color: ink,
        },
        ShellStep::Body => TypeFace {
            family: "Inter",
            weight: 400,
            size_px,
            muted: false,
            color: ink,
        },
        ShellStep::Meta => TypeFace {
            family: "Inter",
            weight: 400,
            size_px,
            muted: true,
            color: ObsidianText::Secondary.color(),
        },
    }
}

/// The front surface keeps the first commit-or-enter action filled.
/// A later one is text, so gold stays a single button.
pub fn calendar_front_actions(actions: &[CalendarAction]) -> Vec<ActionPaint> {
    let mut filled = false;
    actions
        .iter()
        .copied()
        .map(|action| {
            if action == CalendarAction::CommitOrEnter && !filled {
                filled = true;
                calendar_action(CalendarAction::CommitOrEnter)
            } else if action == CalendarAction::CommitOrEnter {
                calendar_action(CalendarAction::Secondary)
            } else {
                calendar_action(action)
            }
        })
        .collect()
}

/// A CalendarSource color stays that source's color. It is not a chrome role.
pub fn calendar_source_color(hex: u32) -> SurfaceColor {
    SurfaceColor::Opaque(hex)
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

pub fn calendar_event_card(source_hex: u32, selected: bool) -> CalendarEventCardPaint {
    let rgb = source_hex & 0x00FF_FFFF;
    CalendarEventCardPaint {
        left_bar_width_px: 3,
        left_bar_color: SurfaceColor::Opaque(rgb),
        fill: SurfaceColor::Wash((rgb << 8) | 0x24),
        border: if selected {
            ObsidianAccent::Champagne.color()
        } else {
            ObsidianBorder::Subtle.color()
        },
        title_color: ObsidianText::Primary.color(),
        time_color: ObsidianText::Secondary.color(),
        time_font_family: "JetBrains Mono",
    }
}

/// Seven columns in the calendar week.
pub fn calendar_week_grid_days() -> u8 {
    7
}

/// Gold line on today. The line is not a filled gold button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayLinePaint {
    pub color: SurfaceColor,
    pub fill: Option<SurfaceColor>,
}

pub fn calendar_today_line() -> TodayLinePaint {
    TodayLinePaint {
        color: ObsidianAccent::Champagne.color(),
        fill: None,
    }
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

pub fn calendar_obsidian_surface() -> CalendarObsidianSurface {
    CalendarObsidianSurface {
        sidebar_bg: ObsidianElevation::Panel.color(),
        cell_bg: ObsidianElevation::Panel.color(),
        out_of_month_bg: ObsidianElevation::Input.color(),
        grid_border: ObsidianBorder::Subtle.color(),
        card_border: ObsidianBorder::Default.color(),
        now_line_color: calendar_today_line().color,
        now_line_height_px: 2,
        mono_font_family: "JetBrains Mono",
    }
}

pub fn calendar_chrome() -> &'static [ChromeRole] {
    &[
        ChromeRole::Navy,
        ChromeRole::Card,
        ChromeRole::QuietGoldTint,
        ChromeRole::Text,
        ChromeRole::Muted,
        ChromeRole::FilledGold,
    ]
}

/// Chrome for one of those pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageShell {
    pub header_count: u8,
    pub header: TypeFace,
    pub steps: [ShellStep; 3],
    pub card: SurfaceColor,
}

pub fn page_shell(_page: ShellPage) -> PageShell {
    PageShell {
        header_count: 1,
        header: shell_type(ShellStep::Title),
        steps: [ShellStep::Title, ShellStep::Body, ShellStep::Meta],
        card: ObsidianElevation::Elevated.color(),
    }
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
}

pub fn paint_actions(actions: &[ShellAction]) -> Vec<ShellActionPaint> {
    let gold = ObsidianAccent::Champagne.color();
    let on_gold = ObsidianAccent::OnChampagne.color();
    let text = ObsidianText::Primary.color();
    let mut filled = false;
    actions
        .iter()
        .copied()
        .map(|action| {
            let commit = matches!(action, ShellAction::Send | ShellAction::Answer);
            if commit && !filled {
                filled = true;
                ShellActionPaint {
                    action,
                    background: Some(gold),
                    text: on_gold,
                }
            } else {
                ShellActionPaint {
                    action,
                    background: None,
                    text,
                }
            }
        })
        .collect()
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

#[cfg_attr(not(test), allow(dead_code))]
pub fn conversation_transcript() -> TranscriptLayout {
    TranscriptLayout {
        stacked_lines: true,
        line_background: None,
        content_max_measure_px: shell_geometry().content_max_measure_px,
    }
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

/// Own messages use the quiet gold wash. Other messages use the card surface.
#[cfg_attr(not(test), allow(dead_code))]
pub fn message_bubble(side: MessageSide) -> MessageBubblePaint {
    let background = match side {
        MessageSide::Own => ChromeRole::QuietGoldTint.color(),
        MessageSide::Other => ChromeRole::Card.color(),
    };
    MessageBubblePaint { background }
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

/// The code card sits on the card surface. The source is monospace.
/// A known language uses the muted syntax colors. An unknown language stays plain.
#[cfg_attr(not(test), allow(dead_code))]
pub fn code_block_card(language: Option<&str>) -> CodeBlockCardPaint {
    CodeBlockCardPaint {
        surface: ChromeRole::Card.color(),
        source_family: "monospace",
        syntax_colors: if language.is_some() { CODE_SYNTAX } else { &[] },
        copy_fill: None,
        copy_text: ChromeRole::Text.color(),
    }
}

/// One painted piece of a **CodeBlock** source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeSyntaxSpan {
    pub text: String,
    pub color: Option<SurfaceColor>,
}

/// Splits a known-language source into muted syntax spans.
/// An unknown language stays one plain span.
pub fn code_syntax_spans(source: &str, language: Option<&str>) -> Vec<CodeSyntaxSpan> {
    if language.is_none() {
        return vec![CodeSyntaxSpan {
            text: source.to_string(),
            color: None,
        }];
    }
    let mut spans = Vec::new();
    let mut rest = source;
    while !rest.is_empty() {
        let ch = rest.chars().next().expect("remaining source");
        let (kind, len) = if ch.is_ascii_alphabetic() || ch == '_' {
            (
                0,
                rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .unwrap_or(rest.len()),
            )
        } else if ch.is_ascii_digit() {
            (
                1,
                rest.find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(rest.len()),
            )
        } else {
            (
                2,
                rest.find(|c: char| c.is_ascii_alphanumeric() || c == '_')
                    .unwrap_or(rest.len()),
            )
        };
        let (text, tail) = rest.split_at(len);
        spans.push(CodeSyntaxSpan {
            text: text.to_string(),
            color: Some(CODE_SYNTAX[kind]),
        });
        rest = tail;
    }
    spans
}

/// An action drawn in the message column. A commit or enter is not one of these.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageColumnAction {
    Other,
}

/// A message column with no commit or enter exposes no filled gold role.
#[cfg_attr(not(test), allow(dead_code))]
pub fn message_column_actions(actions: &[MessageColumnAction]) -> Vec<ActionPaint> {
    actions
        .iter()
        .map(|action| match action {
            MessageColumnAction::Other => ActionPaint {
                fill: None,
                text: ChromeRole::Text.color(),
            },
        })
        .collect()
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

pub fn status(role: StatusRole) -> StatusPaint {
    match role {
        StatusRole::Warning => StatusPaint {
            color: PresenceStatusRole::Away.color(),
            button_background: None,
        },
        StatusRole::Error => StatusPaint {
            color: PresenceStatusRole::Busy.color(),
            button_background: None,
        },
    }
}

/// Obsidian Craft desaturated status banner wash + border + ink (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusBannerPaint {
    pub background: SurfaceColor,
    pub border: SurfaceColor,
    pub text: SurfaceColor,
}

pub fn status_banner_paint(role: StatusRole) -> StatusBannerPaint {
    let text = status(role).color;
    let rgb = match text {
        SurfaceColor::Opaque(hex) => hex & 0x00FF_FFFF,
        SurfaceColor::Wash(hex) => (hex >> 8) & 0x00FF_FFFF,
    };
    StatusBannerPaint {
        background: SurfaceColor::Wash((rgb << 8) | 0x1F),
        border: SurfaceColor::Wash((rgb << 8) | 0x4D),
        text,
    }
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

pub fn type_step(step: TypeStep) -> TypePaint {
    match step {
        TypeStep::Body => TypePaint {
            family: "Inter",
            weight: 400,
            size_px: 14,
            color: ObsidianText::Primary.color(),
        },
        TypeStep::Meta => TypePaint {
            family: "Inter",
            weight: 400,
            size_px: 12,
            color: ObsidianText::Secondary.color(),
        },
    }
}

/// The single page header on Today.
pub fn today_page_header() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 600,
        size_px: 20,
        color: ObsidianText::Primary.color(),
    }
}

/// One card surface, a step above the rail navy. Not a second brand color.
pub fn today_card() -> SurfaceColor {
    ChromeRole::Card.color()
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

pub fn today_obsidian_surface() -> TodayObsidianSurface {
    TodayObsidianSurface {
        hero_bg: ObsidianElevation::Panel.color(),
        card_bg: ObsidianElevation::Panel.color(),
        elevated_bg: today_card(),
        card_border: ObsidianBorder::Subtle.color(),
        hero_border: ObsidianBorder::Default.color(),
        agenda_bar_width_px: 3,
        time_font_family: "JetBrains Mono",
    }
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

pub fn today_hero_slot_surface() -> TodayHeroSlotSurface {
    let live = topbar_live_pill_surface();
    TodayHeroSlotSurface {
        empty_height_px: 44,
        empty_bg: ObsidianElevation::Panel.color(),
        empty_border: ObsidianBorder::Subtle.color(),
        empty_check_color: PresenceStatusRole::Online.color(),
        event_bg: ObsidianElevation::Elevated.color(),
        event_border: ObsidianAccent::Border.color(),
        event_badge_bg: ObsidianAccent::Tint.color(),
        event_badge_text: ObsidianAccent::Champagne.color(),
        live_bg: live.active_bg,
        live_border: live.active_border,
        live_dot: PresenceStatusRole::Online.color(),
        muted_bg: live.muted_bg,
        danger_bg: live.danger_bg,
        danger_text: live.danger_text,
    }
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

pub fn today_agenda_surface() -> TodayAgendaSurface {
    TodayAgendaSurface {
        panel_bg: ObsidianElevation::Panel.color(),
        panel_border: ObsidianBorder::Subtle.color(),
        row_bg: ObsidianElevation::Elevated.color(),
        row_hover_bg: ObsidianElevation::Hover.color(),
        row_border: ObsidianBorder::Subtle.color(),
        now_bg: ObsidianAccent::SubtleWash.color(),
        now_border: ObsidianAccent::Border.color(),
        now_badge_bg: ObsidianAccent::Tint.color(),
        now_badge_text: ObsidianAccent::Champagne.color(),
        inspector_bg: ObsidianElevation::Elevated.color(),
        inspector_border: ObsidianAccent::Border.color(),
        past_opacity_percent: 55,
        past_hover_opacity_percent: 85,
    }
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

pub fn today_unread_surface() -> TodayUnreadSurface {
    TodayUnreadSurface {
        panel_bg: ObsidianElevation::Panel.color(),
        panel_border: ObsidianBorder::Subtle.color(),
        row_bg: ObsidianElevation::Elevated.color(),
        row_hover_bg: ObsidianElevation::Hover.color(),
        row_border: ObsidianBorder::Subtle.color(),
        avatar_bg: ObsidianElevation::Active.color(),
        avatar_border: ObsidianBorder::Default.color(),
        count_pill_bg: ObsidianAccent::Tint.color(),
        count_pill_border: ObsidianAccent::Border.color(),
        count_pill_text: ObsidianAccent::Champagne.color(),
        muted_pill_bg: ObsidianElevation::Elevated.color(),
        muted_pill_border: ObsidianBorder::Subtle.color(),
        muted_pill_text: ObsidianText::Muted.color(),
    }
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

pub fn today_action_paints(actions: &[TodayAction]) -> Vec<ActionPaint> {
    let mut filled = false;
    actions
        .iter()
        .map(|action| match action {
            TodayAction::CommitOrEnter if !filled => {
                filled = true;
                ActionPaint {
                    fill: Some(ObsidianAccent::Champagne.color()),
                    text: ObsidianAccent::OnChampagne.color(),
                }
            }
            TodayAction::CommitOrEnter | TodayAction::Other => ActionPaint {
                fill: None,
                text: ObsidianText::Primary.color(),
            },
        })
        .collect()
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

pub fn today_arrangement() -> TodayArrangement {
    TodayArrangement {
        main: [TodayRegion::Slot, TodayRegion::Agenda],
        beside: TodayRegion::Unread,
    }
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

pub fn drafts_shell(front: DraftsFront) -> DraftsShell {
    let text = ObsidianText::Primary.color();
    let filled_gold = match front {
        DraftsFront::Enter => Some(ActionRole {
            fill: Some(ObsidianAccent::Champagne.color()),
            text: ObsidianAccent::OnChampagne.color(),
        }),
        DraftsFront::Idle => None,
    };
    DraftsShell {
        page_header: TypeRole {
            family: "Inter",
            weight: 600,
            size_px: 20,
            color: text,
        },
        body: TypeRole {
            family: "Inter",
            weight: 400,
            size_px: 14,
            color: text,
        },
        meta: TypeRole {
            family: "Inter",
            weight: 400,
            size_px: 12,
            color: ObsidianText::Secondary.color(),
        },
        card: ObsidianElevation::Elevated.color(),
        filled_gold,
        secondary: ActionRole {
            fill: None,
            text: ChromeRole::Text.color(),
        },
    }
}

/// Obsidian Craft **DraftProposal** master-detail elevation & hairline border roles (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftsObsidianSurface {
    pub list_panel_bg: SurfaceColor,
    pub preview_card_bg: SurfaceColor,
    pub border_subtle: SurfaceColor,
    pub border_default: SurfaceColor,
}

pub fn drafts_obsidian_surface() -> DraftsObsidianSurface {
    DraftsObsidianSurface {
        list_panel_bg: ObsidianElevation::Panel.color(),
        preview_card_bg: ObsidianElevation::Elevated.color(),
        border_subtle: ObsidianBorder::Subtle.color(),
        border_default: ObsidianBorder::Default.color(),
    }
}

/// Settings shows one page header, in the title step.
pub fn settings_page_headers() -> &'static [TypeRole] {
    &[TypeRole {
        family: "Inter",
        weight: 600,
        size_px: 20,
        color: SurfaceColor::Opaque(0xF3_F5_F8),
    }]
}

pub fn settings_body() -> TypeRole {
    TypeRole {
        family: "Inter",
        weight: 400,
        size_px: 14,
        color: ObsidianText::Primary.color(),
    }
}

pub fn settings_meta() -> TypeRole {
    TypeRole {
        family: "Inter",
        weight: 400,
        size_px: 12,
        color: ObsidianText::Secondary.color(),
    }
}

/// One card step on the Obsidian elevation ladder. Not a second brand color.
pub fn settings_card() -> SurfaceColor {
    ObsidianElevation::Elevated.color()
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

pub fn settings_obsidian_surface() -> SettingsObsidianSurface {
    SettingsObsidianSurface {
        nav_panel_bg: ObsidianElevation::Panel.color(),
        detail_canvas_bg: ObsidianElevation::Workspace.color(),
        card_bg: settings_card(),
        border_subtle: ObsidianBorder::Subtle.color(),
        border_default: ObsidianBorder::Default.color(),
        active_tint: ObsidianAccent::Tint.color(),
        active_border: ObsidianAccent::Border.color(),
    }
}

/// Obsidian Craft toggle switch paint for **Settings** (ADR-0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsSwitchPaint {
    pub track_bg: SurfaceColor,
    pub thumb_bg: SurfaceColor,
    pub border: SurfaceColor,
}

pub fn settings_switch_paint(enabled: bool) -> SettingsSwitchPaint {
    if enabled {
        SettingsSwitchPaint {
            track_bg: ObsidianAccent::Champagne.color(),
            thumb_bg: ObsidianAccent::OnChampagne.color(),
            border: ObsidianAccent::Champagne.color(),
        }
    } else {
        SettingsSwitchPaint {
            track_bg: ObsidianElevation::Active.color(),
            thumb_bg: ObsidianText::Secondary.color(),
            border: ObsidianBorder::Default.color(),
        }
    }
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

pub fn settings_action(action: SettingsAction) -> ButtonPaint {
    match action {
        SettingsAction::CommitOrEnter => ButtonPaint {
            background: Some(ObsidianAccent::Champagne.color()),
            text: ObsidianAccent::OnChampagne.color(),
        },
        SettingsAction::Other => ButtonPaint {
            background: None,
            text: ObsidianText::Primary.color(),
        },
    }
}

/// The front surface keeps the first commit-or-enter action filled. Later ones are text.
pub fn settings_front_actions(actions: &[SettingsAction]) -> Vec<ButtonPaint> {
    let mut filled = false;
    actions
        .iter()
        .map(|action| {
            if *action == SettingsAction::CommitOrEnter && filled {
                return settings_action(SettingsAction::Other);
            }
            if *action == SettingsAction::CommitOrEnter {
                filled = true;
            }
            settings_action(*action)
        })
        .collect()
}

/// Front-surface actions for the **Babelfish** studio card: one filled-gold save.
pub fn settings_babelfish_studio_actions() -> &'static [SettingsAction] {
    &[SettingsAction::CommitOrEnter]
}

/// Front-surface actions for the **HubBackup** studio when sealing (no pending replace).
///
/// Create/seal is the only filled-gold commit; restore, save-aside, import, and delete stay text.
pub fn settings_hub_backup_studio_actions() -> &'static [SettingsAction] {
    &[
        SettingsAction::CommitOrEnter,
        SettingsAction::Other,
        SettingsAction::Other,
        SettingsAction::Other,
        SettingsAction::Other,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsStatus {
    Warning,
    Error,
}

pub fn settings_status(status: SettingsStatus) -> SurfaceColor {
    match status {
        SettingsStatus::Warning => PresenceStatusRole::Away.color(),
        SettingsStatus::Error => PresenceStatusRole::Busy.color(),
    }
}

/// Area, preset, and field choices. Active is a quiet gold tint, not a filled button.
pub fn settings_choice(state: NavigationState) -> NavigationPaint {
    navigation(state)
}

/// Colors Settings chrome may paint. Teal is not one of them.
pub fn settings_chrome() -> &'static [SurfaceColor] {
    &[
        SurfaceColor::Opaque(0x0A_0C_0F),
        SurfaceColor::Opaque(0x11_14_19),
        SurfaceColor::Opaque(0x14_18_1F),
        SurfaceColor::Opaque(0x19_1E_27),
        SurfaceColor::Opaque(0x1E_24_30),
        SurfaceColor::Opaque(0x24_2B_38),
        SurfaceColor::Opaque(0x000E_1116),
        SurfaceColor::Opaque(0xF3_F5_F8),
        SurfaceColor::Opaque(0x9B_A3_B0),
        SurfaceColor::Opaque(0x63_6B_78),
        SurfaceColor::Wash(0xFFFF_FF0E),
        SurfaceColor::Wash(0xFFFF_FF17),
        SurfaceColor::Wash(0xFFFF_FF29),
        SurfaceColor::Wash(0xD4A8_4B21),
        SurfaceColor::Wash(0xD4A8_4B4D),
        SurfaceColor::Opaque(0xD4_A8_4B),
        SurfaceColor::Opaque(0xE0_B6_5B),
        SurfaceColor::Opaque(0x3F_B9_7C),
        SurfaceColor::Opaque(0xE0_9F_3E),
        SurfaceColor::Wash(0xE09F_3E1F),
        SurfaceColor::Wash(0xE09F_3E4D),
        SurfaceColor::Opaque(0xE0_5D_5D),
    ]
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

/// Geräte is a flat page. The Account studio stays master-detail.
pub fn settings_page_arrangement(page: SettingsSurfacePage) -> SettingsPageArrangement {
    match page {
        SettingsSurfacePage::AccountStudio => SettingsPageArrangement::MasterDetail,
        SettingsSurfacePage::Devices => SettingsPageArrangement::Flat,
        SettingsSurfacePage::Studio => SettingsPageArrangement::Studio,
    }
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

/// A filled gold button on the section behind the front surface becomes text.
pub fn section_button(
    front: FrontSurface,
    fill: Option<SurfaceColor>,
    text: SurfaceColor,
) -> (Option<SurfaceColor>, SurfaceColor) {
    let gold = ChromeRole::FilledGold.color();
    match front {
        FrontSurface::Section => (fill, text),
        FrontSurface::Cover(_) => {
            if fill == Some(gold) {
                (None, ChromeRole::Text.color())
            } else {
                (fill, text)
            }
        }
    }
}

/// Whether the front surface has an action that commits or enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commit {
    Present,
    Absent,
}

/// The front surface's filled gold button, when it commits or enters.
pub fn front_commit(front: FrontSurface, commit: Commit) -> Option<ActionRole> {
    match (front, commit) {
        (FrontSurface::Section, _) | (_, Commit::Absent) => None,
        (FrontSurface::Cover(_), Commit::Present) => Some(ActionRole {
            fill: Some(ChromeRole::FilledGold.color()),
            text: ChromeRole::Navy.color(),
        }),
    }
}

/// Filled gold on the command palette, stage bar, or reminder banner.
/// Only the front section's commit-or-enter action takes it.
pub fn chrome_commit(
    piece: ShellChrome,
    front: FrontSurface,
    commit: Commit,
    section_has_commit: bool,
) -> Option<ActionRole> {
    let reminder_on_front_section = matches!(
        (piece, front, commit),
        (
            ShellChrome::ReminderBanner,
            FrontSurface::Section,
            Commit::Present
        )
    );
    if reminder_on_front_section && section_has_commit {
        return None;
    }
    reminder_on_front_section.then_some(ActionRole {
        fill: Some(ChromeRole::FilledGold.color()),
        text: ChromeRole::Navy.color(),
    })
}

/// Warning and error on the palette, stage bar, and reminder banner.
/// They are status colors, not a filled gold button.
pub fn chrome_status(piece: ShellChrome, role: StatusRole) -> StatusPaint {
    let _ = piece;
    match role {
        StatusRole::Warning => StatusPaint {
            color: PresenceStatusRole::Away.color(),
            button_background: None,
        },
        StatusRole::Error => StatusPaint {
            color: PresenceStatusRole::Busy.color(),
            button_background: None,
        },
    }
}

/// The MeetingStage stays the provider's page. This system does not skin it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeetingStageSurface {
    pub provider_page: bool,
    pub hub_card: Option<SurfaceColor>,
}

pub fn meeting_stage_surface() -> MeetingStageSurface {
    MeetingStageSurface {
        provider_page: true,
        hub_card: None,
    }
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

pub fn shell_chrome(piece: ShellChrome) -> ChromeFace {
    let _ = piece;
    let text = ObsidianText::Primary.color();
    ChromeFace {
        title: TypeRole {
            family: "Inter",
            weight: 600,
            size_px: 20,
            color: text,
        },
        body: TypeRole {
            family: "Inter",
            weight: 400,
            size_px: 14,
            color: text,
        },
        meta: TypeRole {
            family: "Inter",
            weight: 400,
            size_px: 12,
            color: ObsidianText::Secondary.color(),
        },
        card: ObsidianElevation::Elevated.color(),
        button: ActionRole { fill: None, text },
    }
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

pub fn inset_workspace_geometry() -> InsetWorkspaceGeometry {
    InsetWorkspaceGeometry {
        topbar_height_px: 44,
        rail_width_px: 52,
        workspace_radius_px: 10,
        active_rail_indicator_width_px: 2,
        workspace_inset_right_px: 8,
        workspace_inset_bottom_px: 8,
    }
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

pub fn chat_list_pane_geometry() -> ChatListPaneGeometry {
    ChatListPaneGeometry {
        width_px: 300,
        panel_bg: ObsidianElevation::Panel.color(),
        selected_row_bg: ObsidianElevation::Elevated.color(),
        selected_indicator_width_px: 2,
        selected_indicator_color: ObsidianAccent::Champagne.color(),
        unread_dot_size_px: 7,
        unread_dot_color: ObsidianAccent::Champagne.color(),
        avatar_size_px: 34,
        provider_micro_badge_size_px: 15,
        presence_dot_size_px: 8,
        timestamp_font_family: "JetBrains Mono",
    }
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

pub fn pro_stream_layout() -> ProStreamLayout {
    ProStreamLayout {
        left_aligned: true,
        max_measure_px: 880,
        canvas_bg: ObsidianElevation::Workspace.color(),
        gutter_width_px: 30,
        row_gap_px: 2,
        grouped_pad_top_px: 2,
        grouped_pad_bottom_px: 4,
        avatar_size_px: 30,
        timestamp_font_family: "JetBrains Mono",
    }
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

pub fn pro_stream_message(side: MessageSide) -> ProStreamMessagePaint {
    match side {
        MessageSide::Own => ProStreamMessagePaint {
            background: Some(ObsidianAccent::SubtleWash.color()),
            accent_bar_width_px: 2,
            accent_bar_color: Some(ObsidianAccent::Champagne.color()),
            author_color: ObsidianAccent::Champagne.color(),
            body_color: SurfaceColor::Opaque(0xE2_E7_EF),
            timestamp_color: ObsidianText::Muted.color(),
        },
        MessageSide::Other => ProStreamMessagePaint {
            background: None,
            accent_bar_width_px: 2,
            accent_bar_color: None,
            author_color: ObsidianText::Primary.color(),
            body_color: SurfaceColor::Opaque(0xE2_E7_EF),
            timestamp_color: ObsidianText::Muted.color(),
        },
    }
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

pub fn pro_stream_code_card(language: Option<&str>) -> ProStreamCodeCardPaint {
    ProStreamCodeCardPaint {
        body_bg: ObsidianElevation::CodeBody.color(),
        header_bg: ObsidianElevation::Elevated.color(),
        border: ObsidianBorder::Default.color(),
        header_divider: ObsidianBorder::Subtle.color(),
        source_family: "JetBrains Mono",
        language_color: ObsidianText::Muted.color(),
        copy_text: ObsidianText::Secondary.color(),
        copied_text: ObsidianAccent::Champagne.color(),
        syntax_colors: if language.is_some() { CODE_SYNTAX } else { &[] },
    }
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

pub fn composer_surface(focused: bool) -> ComposerSurfacePaint {
    ComposerSurfacePaint {
        background: ObsidianElevation::Elevated.color(),
        border: if focused {
            ObsidianAccent::Border.color()
        } else {
            ObsidianBorder::Default.color()
        },
        focus_ring: focused.then(|| ObsidianAccent::SubtleWash.color()),
        identity_divider: ObsidianBorder::Subtle.color(),
        identity_text: ObsidianText::Muted.color(),
        identity_account_text: ObsidianText::Secondary.color(),
        send_fill: ObsidianAccent::Champagne.color(),
        send_text: ObsidianAccent::OnChampagne.color(),
        draft_banner_bg: ObsidianElevation::Elevated.color(),
        draft_banner_border: ObsidianAccent::Border.color(),
        draft_badge_bg: ObsidianAccent::Tint.color(),
        draft_badge_text: ObsidianAccent::Champagne.color(),
    }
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

pub fn context_inspector_surface() -> ContextInspectorSurface {
    ContextInspectorSurface {
        width_px: 304,
        panel_bg: ObsidianElevation::Panel.color(),
        card_bg: ObsidianElevation::Elevated.color(),
        card_hover_bg: ObsidianElevation::Hover.color(),
        border_left: ObsidianBorder::Subtle.color(),
        card_border: ObsidianBorder::Subtle.color(),
        card_hover_border: ObsidianBorder::Default.color(),
        header_height_px: 52,
        avatar_size_px: 42,
        event_bar_width_px: 3,
        default_event_bar_color: ObsidianAccent::Champagne.color(),
        mono_font_family: "JetBrains Mono",
    }
}

/// Icon rail column. Narrower than the labeled rail it replaces (`shell_geometry().rail_width_px`).
pub fn icon_rail_width_px() -> u16 {
    inset_workspace_geometry().rail_width_px
}

/// The title bar's leading cluster is not forced to the icon-rail width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleBarLeadingCluster {
    pub forced_width_px: Option<u16>,
}

pub fn title_bar_leading_cluster() -> TitleBarLeadingCluster {
    TitleBarLeadingCluster {
        forced_width_px: None,
    }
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

pub fn shell_geometry() -> &'static ShellGeometry {
    static GEOMETRY: ShellGeometry = ShellGeometry {
        rail_width_px: 220,
        inspector_width_px: 300,
        drafts_list_width_px: 300,
        calls_side_width_px: 340,
        content_max_measure_px: 920,
        calendar_column_min_width_px: 96,
        pad_px: 18,
        gap_px: 14,
    };
    &GEOMETRY
}

/// Logical px cap for max-measure columns (`w_full` + `max_w`): min(available, 920).
pub fn content_max_measure_column_cap_px() -> u16 {
    shell_geometry().content_max_measure_px
}

/// Single GPUI length conversion for shell geometry tokens (ADR-0020).
pub fn shell_geometry_px(length_px: u16) -> gpui_kit::Pixels {
    gpui_kit::px(f32::from(length_px))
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

#[allow(dead_code)]
pub fn stage_layout_mode(surface: HubStageSurface) -> StageLayoutMode {
    match surface {
        HubStageSurface::Shell
        | HubStageSurface::DraftProposalDrafts
        | HubStageSurface::CallsIdle => StageLayoutMode::Fill,
        HubStageSurface::ChatLikeReading => StageLayoutMode::MaxMeasure,
    }
}

/// Readable width cap for **DraftProposal** preview body (Variant B stage fill + measure).
pub fn drafts_preview_content_max_measure_px() -> u16 {
    content_max_measure_column_cap_px()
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

pub fn calls_idle_arrangement() -> CallsIdleArrangement {
    let geometry = shell_geometry();
    CallsIdleArrangement {
        side_width_px: geometry.calls_side_width_px,
        main_max_measure_px: geometry.content_max_measure_px,
        main_stack: [
            CallsIdleMainRegion::DirectorySearch,
            CallsIdleMainRegion::EmptyState,
        ],
        stage_layout: stage_layout_mode(HubStageSurface::CallsIdle),
        main_column_layout: StageLayoutMode::MaxMeasure,
    }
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

pub fn calls_obsidian_surface() -> CallsObsidianSurface {
    CallsObsidianSurface {
        side_panel_bg: ObsidianElevation::Panel.color(),
        stage_bg: ObsidianElevation::ShellCanvas.color(),
        tile_bg: ObsidianElevation::Panel.color(),
        card_bg: ObsidianElevation::Elevated.color(),
        floating_dock_bg: ObsidianElevation::PopoverBackdrop.color(),
        overlay_chip_bg: ObsidianElevation::PopoverBackdrop.color(),
        selected_row_bg: ObsidianElevation::Active.color(),
        border_subtle: ObsidianBorder::Subtle.color(),
        border_default: ObsidianBorder::Default.color(),
        active_border: ObsidianAccent::Champagne.color(),
        header_height_px: 36,
        timer_font_family: "JetBrains Mono",
    }
}

/// Map **NetworkLevel** to its Obsidian Craft signal icon color (Good=emerald, Poor=amber, Bad=red).
pub fn call_signal_icon_color(level: xbabel_core::NetworkLevel) -> SurfaceColor {
    match level {
        xbabel_core::NetworkLevel::Good => PresenceStatusRole::Online.color(),
        xbabel_core::NetworkLevel::Poor => PresenceStatusRole::Away.color(),
        xbabel_core::NetworkLevel::Bad => PresenceStatusRole::Busy.color(),
    }
}

/// Map a **CompanionWidget** to its Lucide icon in the Call cockpit header and panel chrome.
pub fn call_cockpit_widget_icon(widget: xbabel_core::CompanionWidget) -> LucideIcon {
    match widget {
        xbabel_core::CompanionWidget::Chat => LucideIcon::MessageSquare,
        xbabel_core::CompanionWidget::Kalender => LucideIcon::Calendar,
        xbabel_core::CompanionWidget::Mails => LucideIcon::Mail,
    }
}

/// Map a **CockpitSlot** to its schematic mini-dock Lucide icon in widget panel headers.
pub fn call_cockpit_slot_icon(slot: xbabel_core::CockpitSlot) -> LucideIcon {
    match slot {
        xbabel_core::CockpitSlot::Bottom => LucideIcon::DockBottom,
        xbabel_core::CockpitSlot::RightTop => LucideIcon::DockRightTop,
        xbabel_core::CockpitSlot::RightBottom => LucideIcon::DockRightBottom,
    }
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

pub fn call_control_dock_surface() -> CallControlDockSurface {
    CallControlDockSurface {
        dock_bg: SurfaceColor::Wash(0x191E_27D9),
        dock_hover_bg: ObsidianElevation::Elevated.color(),
        dock_border: ObsidianBorder::Default.color(),
        dock_hover_border: ObsidianBorder::Strong.color(),
        divider: ObsidianBorder::Default.color(),
        button_hover_bg: ObsidianElevation::SubtleHover.color(),
        muted_bg: SurfaceColor::Wash(0xE05D_5D24),
        muted_border: SurfaceColor::Wash(0xE05D_5D4D),
        muted_icon: SurfaceColor::Opaque(0xF5_7C_7C),
        share_active_bg: ObsidianAccent::Tint.color(),
        share_active_border: ObsidianAccent::Border.color(),
        share_live_dot: ObsidianAccent::Champagne.color(),
        hangup_bg: PresenceStatusRole::Busy.color(),
        hangup_hover_bg: SurfaceColor::Opaque(0xEB_6B_6B),
        hangup_icon: ObsidianText::Primary.color(),
        idle_opacity: 0.85,
    }
}

/// Hard minimum Hub window size (v1; no icon-rail collapse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinWindowSize {
    pub width_px: u16,
    pub height_px: u16,
}

pub fn min_window_size() -> MinWindowSize {
    MinWindowSize {
        width_px: 1024,
        height_px: 640,
    }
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

#[allow(dead_code)]
pub fn shell_chrome_scroll_ownership(region: ShellChromeScrollRegion) -> VerticalScrollOwnership {
    match region {
        ShellChromeScrollRegion::HubRail
        | ShellChromeScrollRegion::Titlebar
        | ShellChromeScrollRegion::SettingsAreaNavigation
        | ShellChromeScrollRegion::StageHeader => VerticalScrollOwnership::Never,
    }
}

#[allow(dead_code)]
pub fn content_pane_scroll_ownership(region: ContentPaneScrollRegion) -> VerticalScrollOwnership {
    match region {
        ContentPaneScrollRegion::SettingsMaster
        | ContentPaneScrollRegion::SettingsDetail
        | ContentPaneScrollRegion::DraftProposalDraftsList
        | ContentPaneScrollRegion::DraftProposalDraftsPreview
        | ContentPaneScrollRegion::CallsSide
        | ContentPaneScrollRegion::CallsCompanion => VerticalScrollOwnership::OwnScrollbar,
    }
}

pub fn vertical_scrollbar_owned(ownership: VerticalScrollOwnership) -> bool {
    matches!(ownership, VerticalScrollOwnership::OwnScrollbar)
}

/// Fixed shell chrome should clip overflow instead of owning a vertical scrollbar.
pub fn shell_chrome_overflow_hidden(region: ShellChromeScrollRegion) -> bool {
    !vertical_scrollbar_owned(shell_chrome_scroll_ownership(region))
}

/// Whether a rejected scroll policy is the product default (always false for Variant A).
#[allow(dead_code)]
pub fn rejected_scroll_policy_is_product_default(_policy: RejectedScrollPolicy) -> bool {
    false
}

/// Active rail icon uses the quiet gold tint. It is not the filled gold role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconRailPaint {
    pub tint: Option<SurfaceColor>,
    pub card: Option<SurfaceColor>,
}

pub fn icon_rail_icon(state: NavigationState) -> IconRailPaint {
    match state {
        NavigationState::Active => IconRailPaint {
            tint: Some(ChromeRole::QuietGoldTint.color()),
            card: None,
        },
        NavigationState::Inactive => IconRailPaint {
            tint: None,
            card: None,
        },
    }
}

pub fn navigation(state: NavigationState) -> NavigationPaint {
    let text = chrome_color(ChromeRole::Text);
    match state {
        NavigationState::Active => NavigationPaint {
            background: Some(chrome_color(ChromeRole::QuietGoldTint)),
            text,
        },
        NavigationState::Inactive => NavigationPaint {
            background: None,
            text,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_bar_leading_cluster_is_not_forced_to_the_icon_rail_width() {
        assert_ne!(
            title_bar_leading_cluster().forced_width_px,
            Some(icon_rail_width_px())
        );
    }

    #[test]
    fn inactive_icon_rail_has_no_card_surface() {
        let paint = icon_rail_icon(NavigationState::Inactive);
        assert_eq!(paint.card, None);
        assert_ne!(paint.card, Some(ChromeRole::Card.color()));
    }

    #[test]
    fn active_icon_rail_uses_quiet_gold_tint_not_filled_gold() {
        let paint = icon_rail_icon(NavigationState::Active);
        assert_eq!(paint.tint, Some(ChromeRole::QuietGoldTint.color()));
        assert_ne!(paint.tint, Some(ChromeRole::FilledGold.color()));
    }

    #[test]
    fn icon_rail_width_is_narrower_than_the_labeled_rail() {
        assert!(icon_rail_width_px() < shell_geometry().rail_width_px);
        assert_eq!(shell_geometry().rail_width_px, 220);
    }

    #[test]
    fn shell_geometry_rail_width_matches_variant_b_spike() {
        assert_eq!(shell_geometry().rail_width_px, 220);
    }

    #[test]
    fn shell_geometry_inspector_width_matches_variant_b_spike() {
        assert_eq!(shell_geometry().inspector_width_px, 300);
    }

    #[test]
    fn shell_geometry_drafts_list_width_matches_variant_b_spike() {
        assert_eq!(shell_geometry().drafts_list_width_px, 300);
    }

    #[test]
    fn shell_geometry_calls_side_width_matches_variant_b_spike() {
        assert_eq!(shell_geometry().calls_side_width_px, 340);
    }

    #[test]
    fn shell_geometry_content_max_measure_matches_variant_b_spike() {
        assert_eq!(shell_geometry().content_max_measure_px, 920);
    }

    #[test]
    fn shell_geometry_pad_and_gap_match_variant_b_spike() {
        let geometry = shell_geometry();
        assert_eq!(geometry.pad_px, 18);
        assert_eq!(geometry.gap_px, 14);
    }

    #[test]
    fn shell_geometry_calendar_column_min_width_matches_readability_floor() {
        assert_eq!(shell_geometry().calendar_column_min_width_px, 96);
    }

    #[test]
    fn content_max_measure_cap_is_shared_across_reading_surfaces() {
        let cap = content_max_measure_column_cap_px();
        assert_eq!(cap, 920);
        assert_eq!(drafts_preview_content_max_measure_px(), cap);
        assert_eq!(conversation_transcript().content_max_measure_px, cap);
        assert_eq!(calls_idle_arrangement().main_max_measure_px, cap);
    }

    #[test]
    fn shell_geometry_px_matches_direct_gpui_conversion() {
        let gap = shell_geometry().gap_px;
        assert_eq!(
            format!("{:?}", shell_geometry_px(gap)),
            format!("{:?}", gpui_kit::px(f32::from(gap))),
        );
    }

    #[test]
    fn shell_stage_uses_fill_layout_mode() {
        assert_eq!(
            stage_layout_mode(HubStageSurface::Shell),
            StageLayoutMode::Fill
        );
    }

    #[test]
    fn draft_proposal_drafts_stage_uses_fill_layout_mode() {
        assert_eq!(
            stage_layout_mode(HubStageSurface::DraftProposalDrafts),
            StageLayoutMode::Fill
        );
    }

    #[test]
    fn draft_proposal_drafts_preview_honours_variant_b_content_max_measure() {
        assert_eq!(drafts_preview_content_max_measure_px(), 920);
    }

    #[test]
    fn calls_idle_stage_uses_fill_layout_mode() {
        assert_eq!(
            stage_layout_mode(HubStageSurface::CallsIdle),
            StageLayoutMode::Fill
        );
    }

    #[test]
    fn calls_idle_arrangement_stacks_directory_search_above_empty_state() {
        let arrangement = calls_idle_arrangement();
        assert_eq!(
            arrangement.main_stack,
            [
                CallsIdleMainRegion::DirectorySearch,
                CallsIdleMainRegion::EmptyState,
            ]
        );
    }

    #[test]
    fn calls_idle_arrangement_side_width_matches_calls_side_token() {
        let arrangement = calls_idle_arrangement();
        assert_eq!(
            arrangement.side_width_px,
            shell_geometry().calls_side_width_px
        );
    }

    #[test]
    fn calls_idle_arrangement_main_column_uses_max_measure() {
        let arrangement = calls_idle_arrangement();
        assert_eq!(arrangement.main_column_layout, StageLayoutMode::MaxMeasure);
        assert_eq!(
            arrangement.main_max_measure_px,
            shell_geometry().content_max_measure_px
        );
    }

    #[test]
    fn calls_idle_arrangement_stage_uses_fill_layout_mode() {
        assert_eq!(calls_idle_arrangement().stage_layout, StageLayoutMode::Fill);
    }

    #[test]
    fn chat_like_reading_uses_max_measure_layout_mode() {
        assert_eq!(
            stage_layout_mode(HubStageSurface::ChatLikeReading),
            StageLayoutMode::MaxMeasure
        );
    }

    #[test]
    fn min_window_size_matches_v1_narrow_proof_class() {
        let min = min_window_size();
        assert_eq!(min.width_px, 1024);
        assert_eq!(min.height_px, 640);
    }

    #[test]
    fn hub_rail_scroll_ownership_is_never() {
        assert_eq!(
            shell_chrome_scroll_ownership(ShellChromeScrollRegion::HubRail),
            VerticalScrollOwnership::Never,
        );
    }

    #[test]
    fn titlebar_scroll_ownership_is_never() {
        assert_eq!(
            shell_chrome_scroll_ownership(ShellChromeScrollRegion::Titlebar),
            VerticalScrollOwnership::Never,
        );
    }

    #[test]
    fn settings_area_navigation_scroll_ownership_is_never() {
        assert_eq!(
            shell_chrome_scroll_ownership(ShellChromeScrollRegion::SettingsAreaNavigation),
            VerticalScrollOwnership::Never,
        );
    }

    #[test]
    fn stage_header_scroll_ownership_is_never() {
        assert_eq!(
            shell_chrome_scroll_ownership(ShellChromeScrollRegion::StageHeader),
            VerticalScrollOwnership::Never,
        );
    }

    #[test]
    fn settings_area_navigation_uses_overflow_hidden_not_scroll_owner() {
        assert!(shell_chrome_overflow_hidden(
            ShellChromeScrollRegion::SettingsAreaNavigation
        ));
    }

    #[test]
    fn settings_master_scroll_ownership_is_own_scrollbar() {
        assert_eq!(
            content_pane_scroll_ownership(ContentPaneScrollRegion::SettingsMaster),
            VerticalScrollOwnership::OwnScrollbar,
        );
    }

    #[test]
    fn settings_detail_scroll_ownership_is_own_scrollbar() {
        assert_eq!(
            content_pane_scroll_ownership(ContentPaneScrollRegion::SettingsDetail),
            VerticalScrollOwnership::OwnScrollbar,
        );
    }

    #[test]
    fn settings_studio_chrome_never_scrolls_but_panes_own_vertical_overflow() {
        assert!(!vertical_scrollbar_owned(shell_chrome_scroll_ownership(
            ShellChromeScrollRegion::SettingsAreaNavigation,
        )));
        assert!(!vertical_scrollbar_owned(shell_chrome_scroll_ownership(
            ShellChromeScrollRegion::StageHeader,
        )));
        assert!(vertical_scrollbar_owned(content_pane_scroll_ownership(
            ContentPaneScrollRegion::SettingsMaster,
        )));
        assert!(vertical_scrollbar_owned(content_pane_scroll_ownership(
            ContentPaneScrollRegion::SettingsDetail,
        )));
    }

    #[test]
    fn draft_proposal_drafts_list_scroll_ownership_is_own_scrollbar() {
        assert_eq!(
            content_pane_scroll_ownership(ContentPaneScrollRegion::DraftProposalDraftsList),
            VerticalScrollOwnership::OwnScrollbar,
        );
    }

    #[test]
    fn draft_proposal_drafts_preview_scroll_ownership_is_own_scrollbar() {
        assert_eq!(
            content_pane_scroll_ownership(ContentPaneScrollRegion::DraftProposalDraftsPreview),
            VerticalScrollOwnership::OwnScrollbar,
        );
    }

    #[test]
    fn calls_side_scroll_ownership_is_own_scrollbar() {
        assert_eq!(
            content_pane_scroll_ownership(ContentPaneScrollRegion::CallsSide),
            VerticalScrollOwnership::OwnScrollbar,
        );
    }

    #[test]
    fn calls_companion_scroll_ownership_is_own_scrollbar() {
        assert_eq!(
            content_pane_scroll_ownership(ContentPaneScrollRegion::CallsCompanion),
            VerticalScrollOwnership::OwnScrollbar,
        );
    }

    #[test]
    fn stage_unity_scroll_is_not_product_default() {
        assert!(!rejected_scroll_policy_is_product_default(
            RejectedScrollPolicy::StageUnityScroll,
        ));
    }

    #[test]
    fn master_clip_without_scrollbar_is_not_product_default() {
        assert!(!rejected_scroll_policy_is_product_default(
            RejectedScrollPolicy::MasterClipWithoutScrollbar,
        ));
    }

    #[test]
    fn active_navigation_is_a_quiet_gold_tint() {
        let paint = navigation(NavigationState::Active);
        assert_eq!(paint.background, Some(SurfaceColor::Wash(0xD4A8_4B21)));
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn inactive_navigation_is_text_only() {
        let paint = navigation(NavigationState::Inactive);
        assert_eq!(paint.background, None);
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn teal_is_not_a_rail_or_filter_chrome_role() {
        let colors: Vec<SurfaceColor> = rail_and_filter_chrome()
            .iter()
            .map(|role| role.color())
            .collect();
        assert_eq!(
            colors,
            vec![
                SurfaceColor::Opaque(0x0A_0C_0F),
                SurfaceColor::Wash(0xD4A8_4B21),
                SurfaceColor::Opaque(0xF3_F5_F8),
            ]
        );
    }

    #[test]
    fn rail_and_filter_copy_uses_inter() {
        let copy = rail_and_filter_copy();
        assert_eq!(copy.family, "Inter");
        assert_eq!(copy.weight, 400);
    }

    #[test]
    fn rail_and_filter_copy_is_denser_than_pills_and_still_readable() {
        let copy = rail_and_filter_copy();
        // Today's pills: 12px horizontal, 8px vertical, 12px type.
        assert_eq!(copy.pad_x_px, 8);
        assert_eq!(copy.pad_y_px, 4);
        assert_eq!(copy.size_px, 13);
        assert_eq!(copy.line_px, 18);
    }

    #[test]
    fn chats_person_sheet_and_calls_each_show_one_page_header() {
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).header_count, 1);
        }
    }

    #[test]
    fn page_header_is_the_inter_semibold_title_step() {
        let title = shell_type(ShellStep::Title);
        assert_eq!(title.family, "Inter");
        assert_eq!(title.weight, 600);
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).header, title);
        }
    }

    #[test]
    fn inter_semibold_ships_as_a_real_face() {
        assert!(inter_semibold().len() > 20_000);
    }

    #[test]
    fn inter_semibold_is_an_opentype_font() {
        let magic = &inter_semibold()[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled face is an OpenType font"
        );
    }

    #[test]
    fn inter_semibold_names_inter() {
        let bytes = inter_semibold();
        let inter_utf16_be = [0x00, b'I', 0x00, b'n', 0x00, b't', 0x00, b'e', 0x00, b'r'];
        assert!(
            bytes
                .windows(inter_utf16_be.len())
                .any(|window| window == inter_utf16_be),
            "bundled face names Inter"
        );
    }

    #[test]
    fn inter_semibold_names_semibold() {
        let bytes = inter_semibold();
        let semibold_utf16_be = [
            0x00, b'S', 0x00, b'e', 0x00, b'm', 0x00, b'i', 0x00, b'B', 0x00, b'o', 0x00, b'l',
            0x00, b'd',
        ];
        assert!(
            bytes
                .windows(semibold_utf16_be.len())
                .any(|window| window == semibold_utf16_be),
            "bundled face names SemiBold"
        );
    }

    #[test]
    fn inter_semibold_weight_is_six_hundred() {
        assert_eq!(open_type_weight_class(inter_semibold()), 600);
    }

    #[test]
    fn inter_ships_under_the_open_font_license() {
        assert!(inter_license().contains("SIL Open Font License"));
    }

    #[test]
    fn body_step_is_inter_regular() {
        let body = shell_type(ShellStep::Body);
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
        assert!(!body.muted);
    }

    #[test]
    fn meta_step_is_inter_regular_smaller_and_muted() {
        let body = shell_type(ShellStep::Body);
        let meta = shell_type(ShellStep::Meta);
        assert_eq!(meta.family, "Inter");
        assert_eq!(meta.weight, 400);
        assert_eq!(body.size_px, 14);
        assert_eq!(meta.size_px, 12);
        assert!(meta.muted);
        assert_eq!(meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
    }

    #[test]
    fn chats_person_sheet_and_calls_use_the_three_inter_steps() {
        let steps = [ShellStep::Title, ShellStep::Body, ShellStep::Meta];
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).steps, steps);
        }
    }

    #[test]
    fn chats_person_sheet_and_calls_share_one_navy_card() {
        let card = SurfaceColor::Opaque(0x19_1E_27);
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).card, card);
        }
        assert_ne!(card, ChromeRole::Navy.color());
        assert_ne!(card, SurfaceColor::Opaque(0xD4_A8_4B));
    }

    #[test]
    fn sending_a_chat_is_the_filled_gold_commit() {
        let paint = paint_actions(&[ShellAction::Send]);
        assert_eq!(paint.len(), 1);
        assert_eq!(paint[0].action, ShellAction::Send);
        assert_eq!(paint[0].background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(paint[0].text, ChromeRole::Navy.color());
    }

    #[test]
    fn answering_a_call_is_the_filled_gold_enter() {
        let paint = paint_actions(&[ShellAction::Answer]);
        assert_eq!(paint.len(), 1);
        assert_eq!(paint[0].action, ShellAction::Answer);
        assert_eq!(paint[0].background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(paint[0].text, ChromeRole::Navy.color());
    }

    #[test]
    fn other_actions_on_chats_the_person_sheet_and_calls_are_text() {
        let text = SurfaceColor::Opaque(0xF3_F5_F8);
        for action in [
            ShellAction::PlaceCall,
            ShellAction::Refresh,
            ShellAction::Summarize,
            ShellAction::Translate,
            ShellAction::OpenPerson,
            ShellAction::Back,
            ShellAction::Reject,
            ShellAction::Mute,
            ShellAction::Hangup,
            ShellAction::ClosePerson,
        ] {
            let paint = paint_actions(&[action]);
            assert_eq!(paint.len(), 1);
            assert_eq!(paint[0].action, action);
            assert_eq!(paint[0].background, None);
            assert_eq!(paint[0].text, text);
        }
    }

    #[test]
    fn a_surface_shows_at_most_one_filled_gold_button() {
        let gold = SurfaceColor::Opaque(0xD4_A8_4B);
        let paint = paint_actions(&[ShellAction::Answer, ShellAction::Send]);
        assert_eq!(paint.len(), 2);
        let filled = paint
            .iter()
            .filter(|item| item.background == Some(gold))
            .count();
        assert_eq!(filled, 1);
        assert_eq!(paint[0].action, ShellAction::Answer);
        assert_eq!(paint[0].background, Some(gold));
        assert_eq!(paint[1].background, None);
        assert_eq!(paint[1].text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn conversation_transcript_keeps_its_layout() {
        let transcript = conversation_transcript();
        assert!(transcript.stacked_lines);
        assert_eq!(transcript.line_background, None);
    }

    #[test]
    fn own_message_uses_the_quiet_gold_wash_not_the_filled_gold_role() {
        let paint = message_bubble(MessageSide::Own);
        assert_eq!(paint.background, ChromeRole::QuietGoldTint.color());
        assert_ne!(paint.background, ChromeRole::FilledGold.color());
    }

    #[test]
    fn another_persons_message_uses_the_card_surface() {
        let paint = message_bubble(MessageSide::Other);
        assert_eq!(paint.background, ChromeRole::Card.color());
        assert_ne!(paint.background, ChromeRole::FilledGold.color());
        assert_ne!(paint.background, ChromeRole::Navy.color());
    }

    #[test]
    fn code_card_uses_the_card_surface_and_monospace() {
        let paint = code_block_card(Some("rust"));
        assert_eq!(paint.surface, ChromeRole::Card.color());
        assert_eq!(paint.source_family, "monospace");
    }

    #[test]
    fn known_language_code_uses_more_than_one_syntax_color() {
        let spans = code_syntax_spans("fn main() {}", Some("rust"));
        let text: String = spans.iter().map(|span| span.text.as_str()).collect();
        assert_eq!(text, "fn main() {}");
        assert!(spans.windows(2).any(|pair| pair[0].color != pair[1].color));
        let allowed = code_block_card(Some("rust")).syntax_colors;
        for span in spans {
            let color = span.color.expect("known language span");
            assert!(allowed.contains(&color));
        }
    }

    #[test]
    fn code_card_syntax_colors_are_not_gold_warning_or_error() {
        let paint = code_block_card(Some("rust"));
        assert!(!paint.syntax_colors.is_empty());
        let warning = status(StatusRole::Warning).color;
        let error = status(StatusRole::Error).color;
        for color in paint.syntax_colors {
            assert_ne!(*color, ChromeRole::FilledGold.color());
            assert_ne!(*color, ChromeRole::QuietGoldTint.color());
            assert_ne!(*color, warning);
            assert_ne!(*color, error);
        }
    }

    #[test]
    fn code_card_copy_is_a_text_action() {
        let paint = code_block_card(Some("rust"));
        assert_eq!(paint.copy_fill, None);
        assert_eq!(paint.copy_text, ChromeRole::Text.color());
        assert_ne!(paint.copy_text, ChromeRole::FilledGold.color());
    }

    #[test]
    fn code_card_without_a_language_stays_plain_monospace() {
        let paint = code_block_card(None);
        assert_eq!(paint.source_family, "monospace");
        assert!(paint.syntax_colors.is_empty());
    }

    #[test]
    fn message_column_without_a_commit_or_enter_exposes_no_filled_gold() {
        let paints =
            message_column_actions(&[MessageColumnAction::Other, MessageColumnAction::Other]);
        assert_eq!(paints.len(), 2);
        assert!(
            paints
                .iter()
                .all(|paint| paint.fill != Some(ChromeRole::FilledGold.color()))
        );
    }

    #[test]
    fn conversation_transcript_honours_variant_b_content_max_measure() {
        let transcript = conversation_transcript();
        assert_eq!(
            stage_layout_mode(HubStageSurface::ChatLikeReading),
            StageLayoutMode::MaxMeasure
        );
        assert_eq!(
            transcript.content_max_measure_px,
            shell_geometry().content_max_measure_px
        );
        assert_eq!(transcript.content_max_measure_px, 920);
    }

    #[test]
    fn warning_on_these_surfaces_stays_a_status_color() {
        let warning = status(StatusRole::Warning);
        assert_eq!(warning.color, SurfaceColor::Opaque(0xE0_9F_3E));
        assert_eq!(warning.button_background, None);
    }

    #[test]
    fn error_on_these_surfaces_stays_a_status_color() {
        let error = status(StatusRole::Error);
        assert_eq!(error.color, SurfaceColor::Opaque(0xE0_5D_5D));
        assert_eq!(error.button_background, None);
    }

    #[test]
    fn calendar_has_one_inter_semibold_page_header() {
        let header = calendar_page_header();
        assert_eq!(header.family, "Inter");
        assert_eq!(header.weight, 600);
        assert_eq!(header.color, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn calendar_title_step_is_larger_than_the_body() {
        assert_eq!(calendar_page_header().size_px, 20);
        assert_eq!(calendar_body().size_px, 14);
    }

    #[test]
    fn calendar_body_is_inter_regular() {
        let body = calendar_body();
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
        assert_eq!(body.size_px, 14);
        assert_eq!(body.color, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn calendar_meta_is_regular_smaller_and_muted() {
        let meta = calendar_meta();
        assert_eq!(meta.family, "Inter");
        assert_eq!(meta.weight, 400);
        assert_eq!(meta.size_px, 12);
        assert_eq!(calendar_body().size_px, 14);
        assert_eq!(meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
    }

    #[test]
    fn active_calendar_view_is_a_quiet_gold_tint() {
        let paint = calendar_view(NavigationState::Active);
        assert_eq!(paint.background, Some(SurfaceColor::Wash(0xD4A8_4B21)));
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn inactive_calendar_view_is_text_only() {
        let paint = calendar_view(NavigationState::Inactive);
        assert_eq!(paint.background, None);
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn calendar_cards_use_the_shared_navy_card_surface() {
        assert_eq!(calendar_card(), SurfaceColor::Opaque(0x19_1E_27));
    }

    #[test]
    fn calendar_commit_or_enter_action_is_filled_gold() {
        let paint = calendar_action(CalendarAction::CommitOrEnter);
        assert_eq!(paint.fill, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(paint.text, SurfaceColor::Opaque(0x0A_0C_0F));
    }

    #[test]
    fn calendar_secondary_action_is_text_only() {
        let paint = calendar_action(CalendarAction::Secondary);
        assert_eq!(paint.fill, None);
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn calendar_front_surface_fills_at_most_one_gold_button() {
        let paints = calendar_front_actions(&[
            CalendarAction::Secondary,
            CalendarAction::CommitOrEnter,
            CalendarAction::CommitOrEnter,
        ]);
        assert_eq!(paints[1].fill, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(paints[0].fill, None);
        assert_eq!(paints[2].fill, None);
    }

    #[test]
    fn calendar_without_a_commit_action_shows_no_filled_gold() {
        let paints =
            calendar_front_actions(&[CalendarAction::Secondary, CalendarAction::Secondary]);
        assert_eq!(paints.len(), 2);
        assert!(paints.iter().all(|paint| paint.fill.is_none()));
    }

    #[test]
    fn calendar_source_color_stays_that_source_color() {
        assert_eq!(
            calendar_source_color(0x2D_D4_BF),
            SurfaceColor::Opaque(0x2D_D4_BF)
        );
        assert_eq!(
            calendar_source_color(0x60_A5_FA),
            SurfaceColor::Opaque(0x60_A5_FA)
        );
    }

    #[test]
    fn teal_is_not_a_calendar_chrome_role() {
        let colors: Vec<SurfaceColor> = calendar_chrome().iter().map(|role| role.color()).collect();
        assert_eq!(
            colors,
            vec![
                SurfaceColor::Opaque(0x0A_0C_0F),
                SurfaceColor::Opaque(0x19_1E_27),
                SurfaceColor::Wash(0xD4A8_4B21),
                SurfaceColor::Opaque(0xF3_F5_F8),
                SurfaceColor::Opaque(0x9B_A3_B0),
                SurfaceColor::Opaque(0xD4_A8_4B),
            ]
        );
    }

    #[test]
    fn calendar_source_color_is_not_a_chrome_role() {
        let source = calendar_source_color(0x2D_D4_BF);
        let chrome: Vec<SurfaceColor> = calendar_chrome().iter().map(|role| role.color()).collect();
        assert!(!chrome.contains(&source));
    }

    #[test]
    fn drafts_page_header_is_inter_semibold() {
        let header = drafts_shell(DraftsFront::Enter).page_header;
        assert_eq!(header.family, "Inter");
        assert_eq!(header.weight, 600);
    }

    #[test]
    fn drafts_body_is_inter_regular() {
        let body = drafts_shell(DraftsFront::Enter).body;
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
    }

    #[test]
    fn drafts_without_a_commit_action_has_no_filled_gold() {
        assert_eq!(drafts_shell(DraftsFront::Idle).filled_gold, None);
    }

    #[test]
    fn drafts_other_actions_are_text() {
        let secondary = drafts_shell(DraftsFront::Enter).secondary;
        assert_eq!(secondary.fill, None);
        assert_eq!(secondary.text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn drafts_commit_or_enter_is_the_filled_gold_button() {
        let action = drafts_shell(DraftsFront::Enter)
            .filled_gold
            .expect("enter action");
        assert_eq!(action.fill, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(action.text, SurfaceColor::Opaque(0x0A_0C_0F));
    }

    #[test]
    fn drafts_card_is_a_step_on_the_navy_surface() {
        assert_eq!(
            drafts_shell(DraftsFront::Enter).card,
            SurfaceColor::Opaque(0x19_1E_27)
        );
        assert_ne!(
            drafts_shell(DraftsFront::Enter).card,
            ChromeRole::Navy.color()
        );
    }

    #[test]
    fn drafts_meta_is_regular_smaller_and_muted() {
        let shell = drafts_shell(DraftsFront::Enter);
        assert_eq!(shell.meta.family, "Inter");
        assert_eq!(shell.meta.weight, 400);
        assert_eq!(shell.meta.size_px, 12);
        assert!(shell.meta.size_px < shell.body.size_px);
        assert_eq!(shell.meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
        assert_eq!(shell.body.color, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn settings_shows_one_page_header_in_the_title_step() {
        let headers = settings_page_headers();
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].family, "Inter");
        assert_eq!(headers[0].weight, 600);
        assert_eq!(headers[0].size_px, 20);
        assert_eq!(headers[0].color, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn settings_body_is_inter_regular() {
        let body = settings_body();
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
    }

    #[test]
    fn today_page_header_is_inter_semibold() {
        let header = today_page_header();
        assert_eq!(header.family, "Inter");
        assert_eq!(header.weight, 600);
    }

    #[test]
    fn today_body_is_inter_regular() {
        let body = type_step(TypeStep::Body);
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
    }

    #[test]
    fn settings_meta_is_inter_regular_smaller_and_muted() {
        let meta = settings_meta();
        assert_eq!(meta.family, "Inter");
        assert_eq!(meta.weight, 400);
        assert_eq!(meta.size_px, 12);
        assert_eq!(settings_body().size_px, 14);
        assert_eq!(meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
        assert_eq!(settings_body().color, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn settings_cards_are_one_navy_family_surface() {
        let card = settings_card();
        assert_eq!(card, SurfaceColor::Opaque(0x19_1E_27));
        assert_ne!(card, SurfaceColor::Opaque(0xD4_A8_4B));
        assert_ne!(card, SurfaceColor::Opaque(0x2D_D4_BF));
    }

    #[test]
    fn settings_commit_or_enter_is_the_filled_gold_button() {
        let paint = settings_action(SettingsAction::CommitOrEnter);
        assert_eq!(paint.background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(paint.text, SurfaceColor::Opaque(0x0A_0C_0F));
    }

    #[test]
    fn other_settings_actions_are_text() {
        let paint = settings_action(SettingsAction::Other);
        assert_eq!(paint.background, None);
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn settings_front_surface_shows_at_most_one_filled_gold_button() {
        let paints = settings_front_actions(&[
            SettingsAction::CommitOrEnter,
            SettingsAction::Other,
            SettingsAction::CommitOrEnter,
        ]);
        assert_eq!(paints[0].background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(paints[1].background, None);
        assert_eq!(paints[2].background, None);
    }

    #[test]
    fn babelfish_studio_front_surface_shows_one_filled_gold_save() {
        let paints = settings_front_actions(settings_babelfish_studio_actions());
        let filled = paints
            .iter()
            .filter(|paint| paint.background == Some(SurfaceColor::Opaque(0xD4_A8_4B)))
            .count();
        assert_eq!(filled, 1);
        assert_eq!(paints.len(), 1);
    }

    #[test]
    fn hub_backup_studio_front_surface_shows_one_filled_gold_button() {
        let paints = settings_front_actions(settings_hub_backup_studio_actions());
        let filled = paints
            .iter()
            .filter(|paint| paint.background == Some(SurfaceColor::Opaque(0xD4_A8_4B)))
            .count();
        assert_eq!(filled, 1);
        assert!(paints.len() >= 4);
    }

    #[test]
    fn settings_warning_stays_a_status_color() {
        assert_eq!(
            settings_status(SettingsStatus::Warning),
            SurfaceColor::Opaque(0xE0_9F_3E)
        );
        assert_ne!(
            settings_status(SettingsStatus::Warning),
            SurfaceColor::Opaque(0xD4_A8_4B)
        );
    }

    #[test]
    fn settings_error_stays_a_status_color() {
        assert_eq!(
            settings_status(SettingsStatus::Error),
            SurfaceColor::Opaque(0xE0_5D_5D)
        );
        assert_ne!(
            settings_status(SettingsStatus::Error),
            SurfaceColor::Opaque(0xD4_A8_4B)
        );
    }

    #[test]
    fn selected_settings_choice_is_a_quiet_gold_tint() {
        let paint = settings_choice(NavigationState::Active);
        assert_eq!(paint.background, Some(SurfaceColor::Wash(0xD4A8_4B21)));
        assert_ne!(paint.background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    }

    #[test]
    fn teal_is_not_a_settings_chrome_role() {
        let teal = SurfaceColor::Opaque(0x14_B8_A6);
        assert!(!settings_chrome().contains(&teal));
        assert!(settings_chrome().contains(&ObsidianElevation::Panel.color()));
        assert!(settings_chrome().contains(&ObsidianText::Muted.color()));
    }

    #[test]
    fn today_meta_is_inter_regular_smaller_and_muted() {
        let meta = type_step(TypeStep::Meta);
        assert_eq!(meta.family, "Inter");
        assert_eq!(meta.weight, 400);
        assert_eq!(meta.size_px, 12);
        assert_eq!(meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
        assert!(meta.size_px < type_step(TypeStep::Body).size_px);
    }

    #[test]
    fn today_cards_are_one_navy_surface_step() {
        assert_eq!(today_card(), ChromeRole::Card.color());
        assert_ne!(today_card(), SurfaceColor::Opaque(0xD4_A8_4B));
        assert_ne!(today_card(), SurfaceColor::Opaque(0x2D_D4_BF));
        assert_ne!(today_card(), ChromeRole::Navy.color());
    }

    #[test]
    fn today_commit_action_is_a_filled_gold_button() {
        let paints = today_action_paints(&[TodayAction::CommitOrEnter]);
        assert_eq!(
            paints,
            vec![ActionPaint {
                fill: Some(SurfaceColor::Opaque(0xD4_A8_4B)),
                text: SurfaceColor::Opaque(0x0A_0C_0F),
            }]
        );
    }

    #[test]
    fn today_other_actions_are_text() {
        let paints = today_action_paints(&[TodayAction::Other]);
        assert_eq!(
            paints,
            vec![ActionPaint {
                fill: None,
                text: SurfaceColor::Opaque(0xF3_F5_F8),
            }]
        );
    }

    #[test]
    fn today_without_a_commit_action_has_no_filled_gold() {
        let paints = today_action_paints(&[TodayAction::Other, TodayAction::Other]);
        assert_eq!(
            paints,
            vec![
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF3_F5_F8),
                },
            ]
        );
    }

    #[test]
    fn today_shows_at_most_one_filled_gold_button() {
        let paints = today_action_paints(&[
            TodayAction::CommitOrEnter,
            TodayAction::Other,
            TodayAction::CommitOrEnter,
        ]);
        assert_eq!(
            paints,
            vec![
                ActionPaint {
                    fill: Some(SurfaceColor::Opaque(0xD4_A8_4B)),
                    text: SurfaceColor::Opaque(0x0A_0C_0F),
                },
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF3_F5_F8),
                },
            ]
        );
    }

    #[test]
    fn today_keeps_the_slot_agenda_and_unread_column() {
        let arrangement = today_arrangement();
        assert_eq!(arrangement.main, [TodayRegion::Slot, TodayRegion::Agenda]);
        assert_eq!(arrangement.beside, TodayRegion::Unread);
    }

    #[test]
    fn inter_semibold_ships_with_the_app() {
        let bytes = inter_semibold();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled face is an OpenType font"
        );
        let semibold_utf16_be = [
            0x00, b'S', 0x00, b'e', 0x00, b'm', 0x00, b'i', 0x00, b'B', 0x00, b'o', 0x00, b'l',
            0x00, b'd',
        ];
        assert!(
            bytes
                .windows(semibold_utf16_be.len())
                .any(|window| window == semibold_utf16_be),
            "bundled face names SemiBold"
        );
        assert_eq!(open_type_weight_class(bytes), 600);
    }

    #[test]
    fn inter_regular_ships_with_the_app() {
        let bytes = inter_regular();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled face is an OpenType font"
        );
        let inter_utf16_be = [0x00, b'I', 0x00, b'n', 0x00, b't', 0x00, b'e', 0x00, b'r'];
        assert!(
            bytes
                .windows(inter_utf16_be.len())
                .any(|window| window == inter_utf16_be),
            "bundled face names Inter"
        );
    }

    #[test]
    fn command_palette_uses_the_shared_type_card_and_button_roles() {
        assert_eq!(
            shell_chrome(ShellChrome::CommandPalette),
            ChromeFace {
                title: TypeRole {
                    family: "Inter",
                    weight: 600,
                    size_px: 20,
                    color: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                body: TypeRole {
                    family: "Inter",
                    weight: 400,
                    size_px: 14,
                    color: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                meta: TypeRole {
                    family: "Inter",
                    weight: 400,
                    size_px: 12,
                    color: SurfaceColor::Opaque(0x9B_A3_B0),
                },
                card: SurfaceColor::Opaque(0x19_1E_27),
                button: ActionRole {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF3_F5_F8),
                },
            }
        );
    }

    #[test]
    fn stage_bar_uses_the_shared_type_card_and_button_roles() {
        assert_eq!(
            shell_chrome(ShellChrome::StageBar),
            ChromeFace {
                title: TypeRole {
                    family: "Inter",
                    weight: 600,
                    size_px: 20,
                    color: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                body: TypeRole {
                    family: "Inter",
                    weight: 400,
                    size_px: 14,
                    color: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                meta: TypeRole {
                    family: "Inter",
                    weight: 400,
                    size_px: 12,
                    color: SurfaceColor::Opaque(0x9B_A3_B0),
                },
                card: SurfaceColor::Opaque(0x19_1E_27),
                button: ActionRole {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF3_F5_F8),
                },
            }
        );
    }

    #[test]
    fn reminder_banner_uses_the_shared_type_card_and_button_roles() {
        assert_eq!(
            shell_chrome(ShellChrome::ReminderBanner),
            ChromeFace {
                title: TypeRole {
                    family: "Inter",
                    weight: 600,
                    size_px: 20,
                    color: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                body: TypeRole {
                    family: "Inter",
                    weight: 400,
                    size_px: 14,
                    color: SurfaceColor::Opaque(0xF3_F5_F8),
                },
                meta: TypeRole {
                    family: "Inter",
                    weight: 400,
                    size_px: 12,
                    color: SurfaceColor::Opaque(0x9B_A3_B0),
                },
                card: SurfaceColor::Opaque(0x19_1E_27),
                button: ActionRole {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF3_F5_F8),
                },
            }
        );
    }

    #[test]
    fn section_behind_an_open_editor_shows_no_filled_gold() {
        let (fill, text) = section_button(
            FrontSurface::Cover(FrontCover::Editor),
            Some(SurfaceColor::Opaque(0xD4_A8_4B)),
            SurfaceColor::Opaque(0x0A_0C_0F),
        );
        assert_eq!(fill, None);
        assert_eq!(text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn section_behind_an_open_sheet_shows_no_filled_gold() {
        let (fill, text) = section_button(
            FrontSurface::Cover(FrontCover::Sheet),
            Some(SurfaceColor::Opaque(0xD4_A8_4B)),
            SurfaceColor::Opaque(0x0A_0C_0F),
        );
        assert_eq!(fill, None);
        assert_eq!(text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn section_behind_an_open_command_palette_shows_no_filled_gold() {
        let (fill, text) = section_button(
            FrontSurface::Cover(FrontCover::CommandPalette),
            Some(SurfaceColor::Opaque(0xD4_A8_4B)),
            SurfaceColor::Opaque(0x0A_0C_0F),
        );
        assert_eq!(fill, None);
        assert_eq!(text, SurfaceColor::Opaque(0xF3_F5_F8));
    }

    #[test]
    fn section_in_front_keeps_its_filled_gold_button() {
        let (fill, text) = section_button(
            FrontSurface::Section,
            Some(SurfaceColor::Opaque(0xD4_A8_4B)),
            SurfaceColor::Opaque(0x0A_0C_0F),
        );
        assert_eq!(fill, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
        assert_eq!(text, SurfaceColor::Opaque(0x0A_0C_0F));
    }

    #[test]
    fn section_in_front_does_not_take_a_second_filled_gold_role() {
        assert_eq!(front_commit(FrontSurface::Section, Commit::Present), None);
    }

    #[test]
    fn open_editor_with_a_commit_shows_the_filled_gold_button() {
        assert_eq!(
            front_commit(FrontSurface::Cover(FrontCover::Editor), Commit::Present),
            Some(ActionRole {
                fill: Some(SurfaceColor::Opaque(0xD4_A8_4B)),
                text: SurfaceColor::Opaque(0x0A_0C_0F),
            })
        );
    }

    #[test]
    fn open_editor_without_a_commit_shows_no_filled_gold() {
        assert_eq!(
            front_commit(FrontSurface::Cover(FrontCover::Editor), Commit::Absent),
            None
        );
    }

    #[test]
    fn reminder_enter_on_the_front_section_is_filled_gold() {
        assert_eq!(
            chrome_commit(
                ShellChrome::ReminderBanner,
                FrontSurface::Section,
                Commit::Present,
                false
            ),
            Some(ActionRole {
                fill: Some(SurfaceColor::Opaque(0xD4_A8_4B)),
                text: SurfaceColor::Opaque(0x0A_0C_0F),
            })
        );
    }

    #[test]
    fn reminder_yields_when_the_front_section_already_commits() {
        assert_eq!(
            chrome_commit(
                ShellChrome::ReminderBanner,
                FrontSurface::Section,
                Commit::Present,
                true
            ),
            None
        );
    }

    #[test]
    fn reminder_behind_the_command_palette_shows_no_filled_gold() {
        assert_eq!(
            chrome_commit(
                ShellChrome::ReminderBanner,
                FrontSurface::Cover(FrontCover::CommandPalette),
                Commit::Present,
                false
            ),
            None
        );
    }

    #[test]
    fn stage_bar_shows_no_filled_gold_button() {
        assert_eq!(
            chrome_commit(
                ShellChrome::StageBar,
                FrontSurface::Section,
                Commit::Absent,
                false
            ),
            None
        );
    }

    #[test]
    fn command_palette_shows_no_filled_gold_button() {
        assert_eq!(
            chrome_commit(
                ShellChrome::CommandPalette,
                FrontSurface::Cover(FrontCover::CommandPalette),
                Commit::Absent,
                false
            ),
            None
        );
    }

    #[test]
    fn reminder_without_a_commit_shows_no_filled_gold() {
        assert_eq!(
            chrome_commit(
                ShellChrome::ReminderBanner,
                FrontSurface::Section,
                Commit::Absent,
                false
            ),
            None
        );
    }

    #[test]
    fn reminder_warning_is_a_status_color_not_a_filled_gold_button() {
        let paint = chrome_status(ShellChrome::ReminderBanner, StatusRole::Warning);
        assert_eq!(paint.color, SurfaceColor::Opaque(0xE0_9F_3E));
        assert_eq!(paint.button_background, None);
        assert_ne!(paint.color, SurfaceColor::Opaque(0xD4_A8_4B));
    }

    #[test]
    fn stage_bar_error_is_a_status_color_not_a_filled_gold_button() {
        let paint = chrome_status(ShellChrome::StageBar, StatusRole::Error);
        assert_eq!(paint.color, SurfaceColor::Opaque(0xE0_5D_5D));
        assert_eq!(paint.button_background, None);
        assert_ne!(paint.color, SurfaceColor::Opaque(0xD4_A8_4B));
    }

    #[test]
    fn meeting_stage_stays_the_provider_page() {
        let stage = meeting_stage_surface();
        assert!(stage.provider_page);
        assert_eq!(stage.hub_card, None);
    }

    #[test]
    fn surface_palette_has_no_light_variant() {
        assert_eq!(palette_hex(SurfaceColor::Opaque(0x0A_0C_0F)), 0x0A_0C_0F);
        assert_eq!(palette_hex(SurfaceColor::Wash(0xD4A8_4B21)), 0xD4A8_4B21);
    }

    fn palette_hex(color: SurfaceColor) -> u32 {
        match color {
            SurfaceColor::Opaque(hex) => hex,
            SurfaceColor::Wash(hex) => hex,
        }
    }

    fn open_type_weight_class(bytes: &[u8]) -> u16 {
        let table_count = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
        for index in 0..table_count {
            let offset = 12 + index * 16;
            if &bytes[offset..offset + 4] == b"OS/2" {
                let table_offset =
                    u32::from_be_bytes(bytes[offset + 8..offset + 12].try_into().unwrap()) as usize;
                return u16::from_be_bytes([bytes[table_offset + 4], bytes[table_offset + 5]]);
            }
        }
        panic!("OS/2 table missing");
    }

    #[test]
    fn calendar_week_reports_a_seven_day_grid_and_a_gold_today_line() {
        assert_eq!(calendar_week_grid_days(), 7);
        let line = calendar_today_line();
        assert_eq!(line.color, SurfaceColor::Opaque(0xD4_A8_4B));
        assert_eq!(line.fill, None);
        assert_ne!(line.fill, Some(ChromeRole::FilledGold.color()));
        let source = calendar_source_color(0x2D_D4_BF);
        let chrome: Vec<SurfaceColor> = calendar_chrome().iter().map(|role| role.color()).collect();
        assert!(!chrome.contains(&source));
    }

    #[test]
    fn devices_settings_page_is_flat_not_master_detail() {
        assert_eq!(
            settings_page_arrangement(SettingsSurfacePage::Devices),
            SettingsPageArrangement::Flat
        );
        assert_eq!(
            settings_page_arrangement(SettingsSurfacePage::AccountStudio),
            SettingsPageArrangement::MasterDetail
        );
    }

    #[test]
    fn obsidian_elevation_ladder_exposes_neutral_graphite_steps() {
        assert_eq!(
            ObsidianElevation::ShellCanvas.color(),
            SurfaceColor::Opaque(0x0A_0C_0F)
        );
        assert_eq!(
            ObsidianElevation::Workspace.color(),
            SurfaceColor::Opaque(0x11_14_19)
        );
        assert_eq!(
            ObsidianElevation::Panel.color(),
            SurfaceColor::Opaque(0x14_18_1F)
        );
        assert_eq!(
            ObsidianElevation::Elevated.color(),
            SurfaceColor::Opaque(0x19_1E_27)
        );
        assert_eq!(
            ObsidianElevation::Hover.color(),
            SurfaceColor::Opaque(0x1E_24_30)
        );
        assert_eq!(
            ObsidianElevation::Active.color(),
            SurfaceColor::Opaque(0x24_2B_38)
        );
        assert_eq!(
            ObsidianElevation::Input.color(),
            SurfaceColor::Opaque(0x0E1116)
        );
        assert_eq!(
            ObsidianElevation::CodeBody.color(),
            SurfaceColor::Opaque(0x0D_10_15)
        );
        assert_eq!(
            ObsidianElevation::PopoverBackdrop.color(),
            SurfaceColor::Wash(0x0F12_18F5)
        );
    }

    #[test]
    fn obsidian_borders_use_white_alpha_hairlines() {
        assert_eq!(
            ObsidianBorder::Subtle.color(),
            SurfaceColor::Wash(0xFFFF_FF0E)
        );
        assert_eq!(
            ObsidianBorder::Default.color(),
            SurfaceColor::Wash(0xFFFF_FF17)
        );
        assert_eq!(
            ObsidianBorder::Strong.color(),
            SurfaceColor::Wash(0xFFFF_FF29)
        );
    }

    #[test]
    fn obsidian_text_hierarchy_exposes_primary_secondary_and_muted() {
        assert_eq!(
            ObsidianText::Primary.color(),
            SurfaceColor::Opaque(0xF3_F5_F8)
        );
        assert_eq!(
            ObsidianText::Secondary.color(),
            SurfaceColor::Opaque(0x9B_A3_B0)
        );
        assert_eq!(
            ObsidianText::Muted.color(),
            SurfaceColor::Opaque(0x63_6B_78)
        );
    }

    #[test]
    fn champagne_accent_exposes_solid_hover_tint_wash_and_border() {
        assert_eq!(
            ObsidianAccent::Champagne.color(),
            SurfaceColor::Opaque(0xD4_A8_4B)
        );
        assert_eq!(
            ObsidianAccent::ChampagneHover.color(),
            SurfaceColor::Opaque(0xE0_B6_5B)
        );
        assert_eq!(
            ObsidianAccent::OnChampagne.color(),
            SurfaceColor::Opaque(0x0A_0C_0F)
        );
        assert_eq!(
            ObsidianAccent::Tint.color(),
            SurfaceColor::Wash(0xD4A8_4B21)
        );
        assert_eq!(
            ObsidianAccent::SubtleWash.color(),
            SurfaceColor::Wash(0xD4A8_4B0B)
        );
        assert_eq!(
            ObsidianAccent::Border.color(),
            SurfaceColor::Wash(0xD4A8_4B4D)
        );
    }

    #[test]
    fn obsidian_presence_status_uses_desaturated_roles() {
        assert_eq!(
            PresenceStatusRole::Online.color(),
            SurfaceColor::Opaque(0x3F_B9_7C)
        );
        assert_eq!(
            PresenceStatusRole::Away.color(),
            SurfaceColor::Opaque(0xE0_9F_3E)
        );
        assert_eq!(
            PresenceStatusRole::Busy.color(),
            SurfaceColor::Opaque(0xE0_5D_5D)
        );
        assert_eq!(
            PresenceStatusRole::Offline.color(),
            SurfaceColor::Opaque(0x58_60_6E)
        );
    }

    #[test]
    fn chrome_roles_drop_legacy_navy_and_bright_gold_for_obsidian_craft() {
        let legacy = [
            SurfaceColor::Opaque(0x09_10_24),
            SurfaceColor::Opaque(0x16_24_4C),
            SurfaceColor::Opaque(0xF5_C5_42),
            SurfaceColor::Wash(0xF5C5_4233),
        ];
        for role in [
            ChromeRole::Navy,
            ChromeRole::QuietGoldTint,
            ChromeRole::Text,
            ChromeRole::Muted,
            ChromeRole::Card,
            ChromeRole::FilledGold,
        ] {
            assert!(
                !legacy.contains(&role.color()),
                "{role:?} still uses legacy ADR-0017 color"
            );
        }
        assert_eq!(ChromeRole::Navy.color(), SurfaceColor::Opaque(0x0A_0C_0F));
        assert_eq!(ChromeRole::Card.color(), SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(
            ChromeRole::FilledGold.color(),
            SurfaceColor::Opaque(0xD4_A8_4B)
        );
        assert_eq!(
            ChromeRole::QuietGoldTint.color(),
            SurfaceColor::Wash(0xD4A8_4B21)
        );
        assert_eq!(ChromeRole::Text.color(), SurfaceColor::Opaque(0xF3_F5_F8));
        assert_eq!(ChromeRole::Muted.color(), SurfaceColor::Opaque(0x9B_A3_B0));
    }

    #[test]
    fn inter_medium_ships_as_weight_500_opentype_font() {
        let bytes = inter_medium();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled Inter-Medium is an OpenType font"
        );
        let inter_utf16_be = [0x00, b'I', 0x00, b'n', 0x00, b't', 0x00, b'e', 0x00, b'r'];
        assert!(
            bytes
                .windows(inter_utf16_be.len())
                .any(|window| window == inter_utf16_be),
            "bundled face names Inter"
        );
        let medium_utf16_be = [
            0x00, b'M', 0x00, b'e', 0x00, b'd', 0x00, b'i', 0x00, b'u', 0x00, b'm',
        ];
        assert!(
            bytes
                .windows(medium_utf16_be.len())
                .any(|window| window == medium_utf16_be),
            "bundled face names Medium"
        );
        assert_eq!(open_type_weight_class(bytes), 500);
    }

    #[test]
    fn jetbrains_mono_regular_ships_as_weight_400_opentype_font() {
        let bytes = jetbrains_mono_regular();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled JetBrainsMono-Regular is an OpenType font"
        );
        let jb_utf16_be = [
            0x00, b'J', 0x00, b'e', 0x00, b't', 0x00, b'B', 0x00, b'r', 0x00, b'a', 0x00, b'i',
            0x00, b'n', 0x00, b's',
        ];
        assert!(
            bytes
                .windows(jb_utf16_be.len())
                .any(|window| window == jb_utf16_be),
            "bundled face names JetBrains Mono"
        );
        assert_eq!(open_type_weight_class(bytes), 400);
    }

    #[test]
    fn jetbrains_mono_medium_ships_as_weight_500_opentype_font_with_ofl_license() {
        let bytes = jetbrains_mono_medium();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled JetBrainsMono-Medium is an OpenType font"
        );
        let medium_utf16_be = [
            0x00, b'M', 0x00, b'e', 0x00, b'd', 0x00, b'i', 0x00, b'u', 0x00, b'm',
        ];
        assert!(
            bytes
                .windows(medium_utf16_be.len())
                .any(|window| window == medium_utf16_be),
            "bundled face names Medium"
        );
        assert_eq!(open_type_weight_class(bytes), 500);
        assert!(jetbrains_mono_license().contains("SIL Open Font License"));
    }

    #[test]
    fn bundled_fonts_exposes_all_five_obsidian_craft_faces() {
        let fonts = bundled_fonts();
        assert_eq!(fonts.len(), 5);
        assert!(fonts.contains(&inter_regular()));
        assert!(fonts.contains(&inter_medium()));
        assert!(fonts.contains(&inter_semibold()));
        assert!(fonts.contains(&jetbrains_mono_regular()));
        assert!(fonts.contains(&jetbrains_mono_medium()));
    }

    #[test]
    fn lucide_icons_expose_1_5px_stroke_svgs_for_all_hub_roles() {
        let required = [
            LucideIcon::Sun,
            LucideIcon::Calendar,
            LucideIcon::MessageSquare,
            LucideIcon::Users,
            LucideIcon::Hash,
            LucideIcon::Phone,
            LucideIcon::FileText,
            LucideIcon::Settings,
            LucideIcon::Search,
            LucideIcon::Video,
            LucideIcon::Mic,
            LucideIcon::PanelRight,
            LucideIcon::Code,
            LucideIcon::Paperclip,
            LucideIcon::Sparkles,
            LucideIcon::Close,
        ];
        let all = LucideIcon::all();
        for icon in required {
            assert!(
                all.contains(&icon),
                "{icon:?} missing from LucideIcon::all()"
            );
            let svg = icon.svg_str();
            assert!(svg.contains("<svg"), "{icon:?} missing <svg>");
            assert!(
                svg.contains("stroke-width=\"1.5\""),
                "{icon:?} must use 1.5px stroke"
            );
            assert!(
                icon.asset_path().starts_with("icons/lucide/")
                    && icon.asset_path().ends_with(".svg"),
                "{icon:?} asset path must live under icons/lucide/*.svg"
            );
        }
        assert!(lucide_license().contains("ISC License"));
    }

    #[test]
    fn call_cockpit_lucide_icons_expose_valid_svgs_and_paths() {
        let call_lucide = [
            (LucideIcon::MicOff, "icons/lucide/mic-off.svg"),
            (LucideIcon::VideoOff, "icons/lucide/video-off.svg"),
            (LucideIcon::MonitorUp, "icons/lucide/monitor-up.svg"),
            (LucideIcon::PhoneOff, "icons/lucide/phone-off.svg"),
            (LucideIcon::ChevronUp, "icons/lucide/chevron-up.svg"),
            (LucideIcon::ChevronDown, "icons/lucide/chevron-down.svg"),
            (LucideIcon::Signal, "icons/lucide/signal.svg"),
            (LucideIcon::UserPlus, "icons/lucide/user-plus.svg"),
            (LucideIcon::Mail, "icons/lucide/mail.svg"),
            (LucideIcon::RotateCcw, "icons/lucide/rotate-ccw.svg"),
            (LucideIcon::GripVertical, "icons/lucide/grip-vertical.svg"),
            (LucideIcon::Clock, "icons/lucide/clock.svg"),
            (LucideIcon::CalendarPlus, "icons/lucide/calendar-plus.svg"),
            (LucideIcon::Send, "icons/lucide/send.svg"),
        ];
        let all = LucideIcon::all();
        for (icon, expected_path) in call_lucide {
            assert!(
                all.contains(&icon),
                "{icon:?} missing from LucideIcon::all()"
            );
            assert_eq!(icon.asset_path(), expected_path);
            let svg = icon.svg_str();
            assert!(!svg.trim().is_empty(), "{icon:?} svg must be non-empty");
            assert!(svg.contains("<svg"), "{icon:?} missing <svg>");
            assert!(
                svg.contains("viewBox=\"0 0 24 24\""),
                "{icon:?} must use 24x24 viewBox"
            );
            assert!(
                svg.contains("stroke=\"currentColor\""),
                "{icon:?} must use currentColor stroke"
            );
            assert!(
                svg.contains("stroke-width=\"1.5\""),
                "{icon:?} must use 1.5px stroke"
            );
        }

        let mini_dock = [
            (LucideIcon::DockBottom, "icons/lucide/dock-bottom.svg"),
            (LucideIcon::DockRightTop, "icons/lucide/dock-right-top.svg"),
            (
                LucideIcon::DockRightBottom,
                "icons/lucide/dock-right-bottom.svg",
            ),
        ];
        for (icon, expected_path) in mini_dock {
            assert!(
                all.contains(&icon),
                "{icon:?} missing from LucideIcon::all()"
            );
            assert_eq!(icon.asset_path(), expected_path);
            let svg = icon.svg_str();
            assert!(!svg.trim().is_empty(), "{icon:?} svg must be non-empty");
            assert!(svg.contains("<svg"), "{icon:?} missing <svg>");
            assert!(
                svg.contains("viewBox=\"0 0 16 16\""),
                "{icon:?} must use 16x16 viewBox"
            );
            assert!(
                svg.contains("currentColor"),
                "{icon:?} must use currentColor"
            );
        }
    }

    #[test]
    fn today_lucide_icons_expose_valid_svgs_and_paths() {
        let today_icons = [
            (LucideIcon::Check, "icons/lucide/check.svg"),
            (LucideIcon::ArrowLeft, "icons/lucide/arrow-left.svg"),
            (LucideIcon::ExternalLink, "icons/lucide/external-link.svg"),
            (LucideIcon::Plus, "icons/lucide/plus.svg"),
        ];
        let all = LucideIcon::all();
        for (icon, expected_path) in today_icons {
            assert!(
                all.contains(&icon),
                "{icon:?} missing from LucideIcon::all()"
            );
            assert_eq!(icon.asset_path(), expected_path);
            let svg = icon.svg_str();
            assert!(!svg.trim().is_empty(), "{icon:?} svg must be non-empty");
            assert!(svg.contains("<svg"), "{icon:?} missing <svg>");
            assert!(
                svg.contains("viewBox=\"0 0 24 24\""),
                "{icon:?} must use 24x24 viewBox"
            );
            assert!(
                svg.contains("stroke=\"currentColor\""),
                "{icon:?} must use currentColor stroke"
            );
            assert!(
                svg.contains("stroke-width=\"1.5\""),
                "{icon:?} must use 1.5px stroke"
            );
        }
    }

    #[test]
    fn provider_micro_icon_exposes_15px_badge_for_each_provider() {
        use xbabel_core::ProviderKind;

        let teams = provider_micro_icon(&ProviderKind::TeamsOrg);
        assert_eq!(teams.code, "T");
        assert_eq!(teams.accent, SurfaceColor::Opaque(0x8C_9B_F0));
        assert_eq!(teams.size_px, 15);

        let slack = provider_micro_icon(&ProviderKind::Slack);
        assert_eq!(slack.code, "S");
        assert_eq!(slack.accent, SurfaceColor::Opaque(0xD9_8A_A8));
        assert_eq!(slack.size_px, 15);

        let matrix = provider_micro_icon(&ProviderKind::Matrix);
        assert_eq!(matrix.code, "M");
        assert_eq!(matrix.accent, SurfaceColor::Opaque(0x7C_C7_A4));

        let talk = provider_micro_icon(&ProviderKind::NextcloudTalk);
        assert_eq!(talk.code, "N");
        assert_eq!(talk.accent, SurfaceColor::Opaque(0x78_B7_E6));

        let sip = provider_micro_icon(&ProviderKind::Sip);
        assert_eq!(sip.code, "P");
        assert_eq!(sip.accent, ObsidianAccent::Champagne.color());

        for kind in [
            ProviderKind::TeamsPersonal,
            ProviderKind::Jitsi,
            ProviderKind::GoogleMeet,
            ProviderKind::Zoom,
            ProviderKind::BigBlueButton,
            ProviderKind::ExternalPlugin("custom".into()),
        ] {
            let badge = provider_micro_icon(&kind);
            assert!(!badge.code.is_empty());
            assert!((14..=15).contains(&badge.size_px));
        }
    }

    #[test]
    fn inset_workspace_geometry_exposes_obsidian_craft_frame_tokens() {
        let inset = inset_workspace_geometry();
        assert_eq!(inset.topbar_height_px, 44);
        assert_eq!(inset.rail_width_px, 52);
        assert_eq!(icon_rail_width_px(), 52);
        assert_eq!(inset.workspace_radius_px, 10);
        assert_eq!(inset.active_rail_indicator_width_px, 2);
        assert_eq!(inset.workspace_inset_right_px, 8);
        assert_eq!(inset.workspace_inset_bottom_px, 8);
        assert_eq!(
            min_window_size(),
            MinWindowSize {
                width_px: 1024,
                height_px: 640,
            }
        );
    }

    #[test]
    fn chat_list_pane_geometry_matches_obsidian_craft_tokens() {
        let pane = chat_list_pane_geometry();
        assert_eq!(pane.width_px, 300);
        assert_eq!(pane.panel_bg, ObsidianElevation::Panel.color());
        assert_eq!(pane.selected_row_bg, ObsidianElevation::Elevated.color());
        assert_eq!(pane.selected_indicator_width_px, 2);
        assert_eq!(
            pane.selected_indicator_color,
            ObsidianAccent::Champagne.color()
        );
        assert_eq!(pane.unread_dot_size_px, 7);
        assert_eq!(pane.unread_dot_color, ObsidianAccent::Champagne.color());
        assert_eq!(pane.avatar_size_px, 34);
        assert_eq!(pane.provider_micro_badge_size_px, 15);
        assert_eq!(pane.presence_dot_size_px, 8);
        assert_eq!(pane.timestamp_font_family, "JetBrains Mono");
    }

    #[test]
    fn pro_stream_layout_is_left_aligned_with_880px_measure() {
        let layout = pro_stream_layout();
        assert!(layout.left_aligned);
        assert_eq!(layout.max_measure_px, 880);
        assert_eq!(layout.canvas_bg, ObsidianElevation::Workspace.color());
        assert_eq!(layout.gutter_width_px, 30);
        assert_eq!(layout.avatar_size_px, 30);
        assert_eq!(layout.timestamp_font_family, "JetBrains Mono");
    }

    #[test]
    fn pro_stream_own_message_uses_champagne_bar_and_subtle_wash() {
        let own = pro_stream_message(MessageSide::Own);
        assert_eq!(own.accent_bar_width_px, 2);
        assert_eq!(
            own.accent_bar_color,
            Some(ObsidianAccent::Champagne.color())
        );
        assert_eq!(own.background, Some(ObsidianAccent::SubtleWash.color()));
        assert_eq!(own.author_color, ObsidianAccent::Champagne.color());

        let other = pro_stream_message(MessageSide::Other);
        assert_eq!(other.accent_bar_width_px, 2);
        assert_eq!(other.accent_bar_color, None);
        assert_eq!(other.background, None);
        assert_eq!(other.author_color, ObsidianText::Primary.color());
    }

    #[test]
    fn pro_stream_code_card_uses_obsidian_code_body_elevated_header_and_jetbrains_mono() {
        let rust_card = pro_stream_code_card(Some("rust"));
        assert_eq!(rust_card.body_bg, ObsidianElevation::CodeBody.color());
        assert_eq!(rust_card.header_bg, ObsidianElevation::Elevated.color());
        assert_eq!(rust_card.border, ObsidianBorder::Default.color());
        assert_eq!(rust_card.header_divider, ObsidianBorder::Subtle.color());
        assert_eq!(rust_card.source_family, "JetBrains Mono");
        assert_eq!(rust_card.copy_text, ObsidianText::Secondary.color());
        assert_eq!(rust_card.copied_text, ObsidianAccent::Champagne.color());
        assert!(!rust_card.syntax_colors.is_empty());

        let plain_card = pro_stream_code_card(None);
        assert_eq!(plain_card.source_family, "JetBrains Mono");
        assert!(plain_card.syntax_colors.is_empty());
    }

    #[test]
    fn composer_surface_elevates_box_with_focus_ring_and_champagne_send() {
        let idle = composer_surface(false);
        assert_eq!(idle.background, ObsidianElevation::Elevated.color());
        assert_eq!(idle.border, ObsidianBorder::Default.color());
        assert_eq!(idle.focus_ring, None);
        assert_eq!(idle.send_fill, ObsidianAccent::Champagne.color());
        assert_eq!(idle.send_text, ObsidianAccent::OnChampagne.color());
        assert_eq!(idle.draft_banner_bg, ObsidianElevation::Elevated.color());
        assert_eq!(idle.draft_banner_border, ObsidianAccent::Border.color());

        let focused = composer_surface(true);
        assert_eq!(focused.border, ObsidianAccent::Border.color());
        assert_eq!(focused.focus_ring, Some(ObsidianAccent::SubtleWash.color()));
    }

    #[test]
    fn context_inspector_surface_exposes_304px_obsidian_panel_and_elevated_cards() {
        let inspector = context_inspector_surface();
        assert_eq!(inspector.width_px, 304);
        assert_eq!(inspector.panel_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(inspector.card_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(inspector.border_left, ObsidianBorder::Subtle.color());
        assert_eq!(inspector.card_border, ObsidianBorder::Subtle.color());
        assert_eq!(inspector.mono_font_family, "JetBrains Mono");
    }

    #[test]
    fn calendar_event_card_preserves_source_color_with_desaturated_fill_and_3px_left_bar() {
        let idle = calendar_event_card(0x2D_D4_BF, false);
        assert_eq!(idle.left_bar_width_px, 3);
        assert_eq!(idle.left_bar_color, SurfaceColor::Opaque(0x2D_D4_BF));
        assert_eq!(idle.fill, SurfaceColor::Wash(0x2DD4_BF24));
        assert_eq!(idle.border, ObsidianBorder::Subtle.color());
        assert_eq!(idle.title_color, SurfaceColor::Opaque(0xF3_F5_F8));
        assert_eq!(idle.time_color, SurfaceColor::Opaque(0x9B_A3_B0));
        assert_eq!(idle.time_font_family, "JetBrains Mono");

        let selected = calendar_event_card(0x2D_D4_BF, true);
        assert_eq!(selected.border, SurfaceColor::Opaque(0xD4_A8_4B));
    }

    #[test]
    fn calendar_obsidian_surface_uses_panel_sidebar_hairline_borders_and_champagne_now_line() {
        let cal = calendar_obsidian_surface();
        assert_eq!(cal.sidebar_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(cal.cell_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(cal.out_of_month_bg, SurfaceColor::Opaque(0x0E1116));
        assert_eq!(cal.grid_border, ObsidianBorder::Subtle.color());
        assert_eq!(cal.card_border, ObsidianBorder::Default.color());
        assert_eq!(cal.now_line_color, SurfaceColor::Opaque(0xD4_A8_4B));
        assert_eq!(cal.now_line_height_px, 2);
        assert_eq!(cal.mono_font_family, "JetBrains Mono");
    }

    #[test]
    fn today_obsidian_surface_uses_obsidian_cards_hairline_borders_and_3px_agenda_bar() {
        let today = today_obsidian_surface();
        assert_eq!(today.hero_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(today.card_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(today.elevated_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(today.card_border, ObsidianBorder::Subtle.color());
        assert_eq!(today.hero_border, ObsidianBorder::Default.color());
        assert_eq!(today.agenda_bar_width_px, 3);
        assert_eq!(today.time_font_family, "JetBrains Mono");
    }

    #[test]
    fn today_hero_slot_surface_uses_compact_empty_height_and_obsidian_state_roles() {
        let slot = today_hero_slot_surface();
        assert_eq!(slot.empty_height_px, 44);
        assert_eq!(slot.empty_bg, ObsidianElevation::Panel.color());
        assert_eq!(slot.empty_border, ObsidianBorder::Subtle.color());
        assert_eq!(slot.empty_check_color, PresenceStatusRole::Online.color());
        assert_eq!(slot.event_bg, ObsidianElevation::Elevated.color());
        assert_eq!(slot.event_border, ObsidianAccent::Border.color());
        assert_eq!(slot.event_badge_bg, ObsidianAccent::Tint.color());
        assert_eq!(slot.event_badge_text, ObsidianAccent::Champagne.color());
        assert_eq!(slot.live_bg, topbar_live_pill_surface().active_bg);
        assert_eq!(slot.live_border, topbar_live_pill_surface().active_border);
        assert_eq!(slot.live_dot, PresenceStatusRole::Online.color());
        assert_eq!(slot.danger_bg, topbar_live_pill_surface().danger_bg);
        assert_eq!(slot.danger_text, topbar_live_pill_surface().danger_text);
    }

    #[test]
    fn today_agenda_surface_uses_panel_elevated_rows_champagne_now_and_past_opacity() {
        let agenda = today_agenda_surface();
        assert_eq!(agenda.panel_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(agenda.row_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(agenda.row_hover_bg, SurfaceColor::Opaque(0x1E_24_30));
        assert_eq!(agenda.now_bg, ObsidianAccent::SubtleWash.color());
        assert_eq!(agenda.now_border, ObsidianAccent::Border.color());
        assert_eq!(agenda.now_badge_bg, ObsidianAccent::Tint.color());
        assert_eq!(agenda.now_badge_text, ObsidianAccent::Champagne.color());
        assert_eq!(agenda.inspector_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(agenda.inspector_border, ObsidianAccent::Border.color());
        assert_eq!(agenda.past_opacity_percent, 55);
        assert_eq!(agenda.past_hover_opacity_percent, 85);
    }

    #[test]
    fn drafts_obsidian_surface_uses_panel_list_elevated_preview_and_hairline_borders() {
        let drafts = drafts_obsidian_surface();
        assert_eq!(drafts.list_panel_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(drafts.preview_card_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(drafts.border_subtle, ObsidianBorder::Subtle.color());
        assert_eq!(drafts.border_default, ObsidianBorder::Default.color());
    }

    #[test]
    fn settings_obsidian_surface_uses_panel_nav_elevated_cards_and_hairline_borders() {
        let settings = settings_obsidian_surface();
        assert_eq!(settings.nav_panel_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(settings.detail_canvas_bg, SurfaceColor::Opaque(0x11_14_19));
        assert_eq!(settings.card_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(settings.border_subtle, ObsidianBorder::Subtle.color());
        assert_eq!(settings.border_default, ObsidianBorder::Default.color());
        assert_eq!(settings.active_tint, ObsidianAccent::Tint.color());
        assert_eq!(settings.active_border, ObsidianAccent::Border.color());
    }

    #[test]
    fn settings_switch_paint_uses_champagne_when_enabled_and_obsidian_active_when_disabled() {
        let on = settings_switch_paint(true);
        assert_eq!(on.track_bg, SurfaceColor::Opaque(0xD4_A8_4B));
        assert_eq!(on.thumb_bg, SurfaceColor::Opaque(0x0A_0C_0F));
        assert_eq!(on.border, ObsidianAccent::Champagne.color());

        let off = settings_switch_paint(false);
        assert_eq!(off.track_bg, SurfaceColor::Opaque(0x24_2B_38));
        assert_eq!(off.thumb_bg, SurfaceColor::Opaque(0x9B_A3_B0));
        assert_eq!(off.border, ObsidianBorder::Default.color());
    }

    #[test]
    fn calls_obsidian_surface_uses_panel_side_cinema_stage_and_popover_floating_dock() {
        let calls = calls_obsidian_surface();
        assert_eq!(calls.side_panel_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(calls.stage_bg, SurfaceColor::Opaque(0x0A_0C_0F));
        assert_eq!(calls.tile_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(calls.card_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(
            calls.floating_dock_bg,
            ObsidianElevation::PopoverBackdrop.color()
        );
        assert_eq!(
            calls.overlay_chip_bg,
            ObsidianElevation::PopoverBackdrop.color()
        );
        assert_eq!(calls.selected_row_bg, SurfaceColor::Opaque(0x24_2B_38));
        assert_eq!(calls.border_subtle, ObsidianBorder::Subtle.color());
        assert_eq!(calls.border_default, ObsidianBorder::Default.color());
        assert_eq!(calls.active_border, SurfaceColor::Opaque(0xD4_A8_4B));
        assert_eq!(calls.timer_font_family, "JetBrains Mono");
    }

    #[test]
    fn status_banner_paint_uses_desaturated_obsidian_washes_not_legacy_amber() {
        let warn = status_banner_paint(StatusRole::Warning);
        assert_eq!(warn.background, SurfaceColor::Wash(0xE09F_3E1F));
        assert_eq!(warn.border, SurfaceColor::Wash(0xE09F_3E4D));
        assert_eq!(warn.text, SurfaceColor::Opaque(0xE0_9F_3E));

        let err = status_banner_paint(StatusRole::Error);
        assert_eq!(err.background, SurfaceColor::Wash(0xE05D_5D1F));
        assert_eq!(err.border, SurfaceColor::Wash(0xE05D_5D4D));
        assert_eq!(err.text, SurfaceColor::Opaque(0xE0_5D_5D));
    }

    #[test]
    fn presence_status_color_maps_all_presence_variants() {
        use xbabel_core::PresenceStatus;
        assert_eq!(
            presence_status_color(PresenceStatus::Available),
            PresenceStatusRole::Online.color()
        );
        assert_eq!(
            presence_status_color(PresenceStatus::Away),
            PresenceStatusRole::Away.color()
        );
        assert_eq!(
            presence_status_color(PresenceStatus::Busy),
            PresenceStatusRole::Busy.color()
        );
        assert_eq!(
            presence_status_color(PresenceStatus::InCall),
            PresenceStatusRole::Busy.color()
        );
        assert_eq!(
            presence_status_color(PresenceStatus::Offline),
            PresenceStatusRole::Offline.color()
        );
    }

    #[test]
    fn settings_chrome_contains_every_settings_surface_color() {
        let allowed = settings_chrome();
        assert!(allowed.contains(&settings_meta().color));
        assert!(allowed.contains(&settings_body().color));
        for header in settings_page_headers() {
            assert!(allowed.contains(&header.color));
        }
        assert!(allowed.contains(&settings_card()));
        let obsidian = settings_obsidian_surface();
        for color in [
            obsidian.nav_panel_bg,
            obsidian.detail_canvas_bg,
            obsidian.card_bg,
            obsidian.border_subtle,
            obsidian.border_default,
            obsidian.active_tint,
            obsidian.active_border,
        ] {
            assert!(
                allowed.contains(&color),
                "missing {color:?} in settings_chrome"
            );
        }
        for enabled in [false, true] {
            let sw = settings_switch_paint(enabled);
            assert!(allowed.contains(&sw.track_bg));
            assert!(allowed.contains(&sw.thumb_bg));
            assert!(allowed.contains(&sw.border));
        }
        for action in [SettingsAction::CommitOrEnter, SettingsAction::Other] {
            let paint = settings_action(action);
            assert!(allowed.contains(&paint.text));
            if let Some(bg) = paint.background {
                assert!(allowed.contains(&bg));
            }
        }
    }

    #[test]
    fn settings_chrome_contains_the_account_error_banner() {
        let allowed = settings_chrome();
        let warn = status_banner_paint(StatusRole::Warning);
        assert!(
            allowed.contains(&warn.background),
            "account error banner background {warn:?}"
        );
        assert!(allowed.contains(&warn.border));
        assert!(allowed.contains(&warn.text));
    }

    #[test]
    fn call_signal_icon_color_maps_network_level_to_obsidian_status_colors() {
        assert_eq!(
            call_signal_icon_color(xbabel_core::NetworkLevel::Good),
            PresenceStatusRole::Online.color()
        );
        assert_eq!(
            call_signal_icon_color(xbabel_core::NetworkLevel::Poor),
            PresenceStatusRole::Away.color()
        );
        assert_eq!(
            call_signal_icon_color(xbabel_core::NetworkLevel::Bad),
            PresenceStatusRole::Busy.color()
        );
    }

    #[test]
    fn call_cockpit_header_uses_36px_height_and_lucide_widget_icons() {
        assert_eq!(calls_obsidian_surface().header_height_px, 36);
        assert_eq!(
            call_cockpit_widget_icon(xbabel_core::CompanionWidget::Chat),
            LucideIcon::MessageSquare
        );
        assert_eq!(
            call_cockpit_widget_icon(xbabel_core::CompanionWidget::Kalender),
            LucideIcon::Calendar
        );
        assert_eq!(
            call_cockpit_widget_icon(xbabel_core::CompanionWidget::Mails),
            LucideIcon::Mail
        );
    }

    #[test]
    fn call_control_dock_surface_uses_obsidian_glass_rose_mute_champagne_share_and_red_hangup() {
        let dock = call_control_dock_surface();
        assert_eq!(dock.dock_bg, SurfaceColor::Wash(0x191E_27D9));
        assert_eq!(dock.dock_hover_bg, ObsidianElevation::Elevated.color());
        assert_eq!(dock.dock_border, ObsidianBorder::Default.color());
        assert_eq!(dock.dock_hover_border, ObsidianBorder::Strong.color());
        assert_eq!(dock.divider, ObsidianBorder::Default.color());
        assert_eq!(dock.muted_bg, SurfaceColor::Wash(0xE05D_5D24));
        assert_eq!(dock.muted_icon, SurfaceColor::Opaque(0xF5_7C_7C));
        assert_eq!(dock.share_active_bg, ObsidianAccent::Tint.color());
        assert_eq!(dock.share_live_dot, ObsidianAccent::Champagne.color());
        assert_eq!(dock.hangup_bg, PresenceStatusRole::Busy.color());
        assert_eq!(dock.hangup_icon, ObsidianText::Primary.color());
        assert!(dock.idle_opacity > 0.7 && dock.idle_opacity < 1.0);
    }

    #[test]
    fn call_cockpit_slot_icon_maps_each_slot_to_schematic_dock_icon() {
        assert_eq!(
            call_cockpit_slot_icon(xbabel_core::CockpitSlot::Bottom),
            LucideIcon::DockBottom
        );
        assert_eq!(
            call_cockpit_slot_icon(xbabel_core::CockpitSlot::RightTop),
            LucideIcon::DockRightTop
        );
        assert_eq!(
            call_cockpit_slot_icon(xbabel_core::CockpitSlot::RightBottom),
            LucideIcon::DockRightBottom
        );
    }

    #[test]
    fn today_unread_surface_separates_panel_elevated_hover_and_avatar_tokens() {
        let unread = today_unread_surface();
        assert_eq!(unread.panel_bg, SurfaceColor::Opaque(0x14_18_1F));
        assert_eq!(unread.row_bg, SurfaceColor::Opaque(0x19_1E_27));
        assert_eq!(unread.row_hover_bg, SurfaceColor::Opaque(0x1E_24_30));
        assert_eq!(unread.avatar_bg, SurfaceColor::Opaque(0x24_2B_38));
        assert_eq!(unread.avatar_border, ObsidianBorder::Default.color());
        assert_eq!(unread.count_pill_text, SurfaceColor::Opaque(0xD4_A8_4B));
        assert_eq!(unread.muted_pill_text, SurfaceColor::Opaque(0x63_6B_78));
    }
}
