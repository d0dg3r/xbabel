mod alone_bar;
mod chat_column;
pub(crate) mod dial;
mod dock_menus;
mod drawn_tiles;
mod held_call_bar;
mod hold;
pub(crate) mod jitsi_wait;
mod lobby_bar;
mod lobby_wait;
mod media;
mod notice_bar;
mod room_sound_bar;
mod share_frame;
mod share_question_bar;
mod tile_marks;
mod timer_bar;
mod widgets;

pub(crate) use chat_column::CockpitUiState;
use chat_column::WidgetBodyHeight;

use super::*;
use controller::{CockpitParticipantChip, CockpitWidgetPanel, CockpitWidgetPill};
use xbabel_core::{CockpitSlot, CompanionWidget};

#[derive(Clone, Copy)]
struct DraggedCockpitWidget {
    widget: CompanionWidget,
}

struct DraggedCockpitPreview {
    label: SharedString,
}

impl Render for DraggedCockpitPreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let calls_surface = surface::calls_obsidian_surface();
        div()
            .px_3()
            .py_1()
            .rounded_md()
            .bg(surface_rgba(calls_surface.floating_dock_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.active_border))
            .text_xs()
            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
            .child(self.label.clone())
    }
}

fn widget_element_tag(widget: CompanionWidget) -> &'static str {
    match widget {
        CompanionWidget::Chat => "chat",
        CompanionWidget::Mails => "mails",
        CompanionWidget::Kalender => "kalender",
    }
}

fn slot_element_tag(slot: CockpitSlot) -> &'static str {
    match slot {
        CockpitSlot::Bottom => "bottom",
        CockpitSlot::RightTop => "right-top",
        CockpitSlot::RightBottom => "right-bottom",
    }
}

/// The cockpit row under the toolbar: the media column, then the side column.
/// `h_flex` centers on the cross axis; that shrank the media column to its content and
/// left an empty band above the **Participant** tiles, so the row stretches its columns.
fn cockpit_workspace_row() -> Stateful<Div> {
    h_flex()
        .id("call-cockpit-workspace")
        .items_stretch()
        .flex_1()
        .min_h_0()
        .gap_2()
}

/// The remote **Participant** tiles of a **Call** without a shared screen. They fill the
/// stage from the top instead of sitting centered in it.
fn camera_tile_grid() -> Stateful<Div> {
    h_flex()
        .id("call-tile-grid")
        .items_stretch()
        .flex_1()
        .flex_wrap()
        .gap_3()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MediaStageSection {
    CompactCameraStrip,
    LargeSharedScreen,
    CameraTileGrid,
    EmptyHint,
}

fn media_stage_sections(vm: &controller::CallStageViewModel) -> Vec<MediaStageSection> {
    match vm.layout {
        controller::CallStageLayout::CameraStripAboveShare => {
            let mut sections = Vec::new();
            if !vm.remote_tiles.is_empty() {
                sections.push(MediaStageSection::CompactCameraStrip);
            }
            if vm.shared_screen.is_some() {
                sections.push(MediaStageSection::LargeSharedScreen);
            }
            sections
        }
        controller::CallStageLayout::TileGrid => {
            let any_camera =
                vm.self_view_pip.is_some() || vm.remote_tiles.iter().any(|tile| tile.has_video);
            if !vm.remote_tiles.is_empty() && !any_camera {
                // Without any camera, large tiles only frame avatars: a chip strip is enough.
                vec![MediaStageSection::CompactCameraStrip]
            } else if !vm.remote_tiles.is_empty() {
                vec![MediaStageSection::CameraTileGrid]
            } else {
                vec![MediaStageSection::EmptyHint]
            }
        }
    }
}

/// How tall the media stage is in the cockpit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StageHeight {
    /// Camera tiles or the empty hint: the stage takes the height left.
    Fill,
    /// Only the compact strip: as tall as the strip plus room for the control dock.
    Strip,
    /// A shared screen: as tall as the shared frame at the stage's width, so the widget below
    /// starts under the picture.
    SharedFrame,
}

/// Room the compact stage keeps below its strip for the floating control dock.
const STAGE_DOCK_ROOM_PX: f32 = 76.;

/// The least height the bottom widget keeps under a stage that does not fill.
const BOTTOM_WIDGET_MIN_PX: f32 = 200.;

/// The shape of a shared frame before its first picture arrives.
const SHARED_FRAME_DEFAULT_RATIO: f32 = 16. / 9.;

fn stage_height(sections: &[MediaStageSection]) -> StageHeight {
    if sections.contains(&MediaStageSection::LargeSharedScreen) {
        StageHeight::SharedFrame
    } else if sections == [MediaStageSection::CompactCameraStrip] {
        StageHeight::Strip
    } else {
        StageHeight::Fill
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CameraStripMode {
    VideoTiles,
    CompactChips,
    Collapsed,
}

pub(crate) fn camera_strip_mode(any_remote_video_live: bool, collapsed: bool) -> CameraStripMode {
    if collapsed {
        CameraStripMode::Collapsed
    } else if any_remote_video_live {
        CameraStripMode::VideoTiles
    } else {
        CameraStripMode::CompactChips
    }
}

pub(crate) fn call_health_status_role(
    level: xbabel_core::NetworkLevel,
) -> Option<surface::StatusRole> {
    match level {
        xbabel_core::NetworkLevel::Good => None,
        xbabel_core::NetworkLevel::Poor => Some(surface::StatusRole::Warning),
        xbabel_core::NetworkLevel::Bad => Some(surface::StatusRole::Error),
    }
}

fn audio_button_caption(state: &controller::CallAudioPopoverState) -> String {
    let tag = state
        .noise_options
        .iter()
        .find(|opt| opt.selected)
        .map(|opt| match opt.mode {
            xbabel_core::NoiseSuppression::Auto => "Auto",
            xbabel_core::NoiseSuppression::Low => "Low",
            xbabel_core::NoiseSuppression::Off => "Off",
        })
        .unwrap_or("Auto");
    format!("{} · {tag}", state.button_label)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CallDockButtonIcons {
    pub mic: surface::LucideIcon,
    pub mic_muted_tint: bool,
    pub audio_chevron: surface::LucideIcon,
    pub camera: surface::LucideIcon,
    pub camera_chevron: surface::LucideIcon,
    pub share: surface::LucideIcon,
    pub share_live_dot: bool,
    pub hangup: surface::LucideIcon,
}

pub(crate) fn call_dock_button_icons(
    muted: bool,
    camera_on: bool,
    sharing: bool,
) -> CallDockButtonIcons {
    CallDockButtonIcons {
        mic: if muted {
            surface::LucideIcon::MicOff
        } else {
            surface::LucideIcon::Mic
        },
        mic_muted_tint: muted,
        audio_chevron: surface::LucideIcon::ChevronUp,
        camera: if camera_on {
            surface::LucideIcon::Video
        } else {
            surface::LucideIcon::VideoOff
        },
        camera_chevron: surface::LucideIcon::ChevronUp,
        share: surface::LucideIcon::MonitorUp,
        share_live_dot: sharing,
        hangup: surface::LucideIcon::PhoneOff,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct CallDockPopoverState {
    pub audio_open: bool,
    pub camera_open: bool,
    pub share_open: bool,
    pub people_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallDockAction {
    ToggleMute,
    ToggleAudioPopover,
    ToggleCamera,
    ToggleCameraPicker,
    ToggleScreenShare,
    ToggleHold,
    HangUp,
}

pub(crate) fn dispatch_call_dock_action(
    hub: &mut controller::HubController,
    account_id: &AccountId,
    popovers: &mut CallDockPopoverState,
    action: CallDockAction,
) -> bool {
    match action {
        CallDockAction::ToggleMute => {
            let _ = hub.toggle_mute(account_id);
            false
        }
        CallDockAction::ToggleAudioPopover => {
            popovers.audio_open = !popovers.audio_open;
            if popovers.audio_open {
                popovers.camera_open = false;
                popovers.share_open = false;
                popovers.people_open = false;
                let _ = hub.open_call_audio_menu(account_id);
            }
            false
        }
        CallDockAction::ToggleCamera => {
            let _ = hub.toggle_camera(account_id);
            true
        }
        CallDockAction::ToggleCameraPicker => {
            popovers.camera_open = !popovers.camera_open;
            if popovers.camera_open {
                popovers.share_open = false;
                popovers.audio_open = false;
                popovers.people_open = false;
                let _ = hub.refresh_call_cameras(account_id);
            }
            false
        }
        CallDockAction::ToggleScreenShare => {
            if hub.call_share_toolbar_state().sharing {
                let _ = hub.stop_screen_share(account_id);
                popovers.share_open = false;
                true
            } else {
                popovers.share_open = !popovers.share_open;
                if popovers.share_open {
                    popovers.camera_open = false;
                    popovers.audio_open = false;
                    popovers.people_open = false;
                    let _ = hub.refresh_call_share_sources(account_id);
                }
                false
            }
        }
        CallDockAction::ToggleHold => {
            let resume = hub
                .call_hold_view()
                .is_some_and(|view| view.button_label == hub.call_hold_resume_label());
            let _ = hub.hold_call(!resume);
            false
        }
        CallDockAction::HangUp => {
            let _ = hub.hangup_call(account_id);
            *popovers = CallDockPopoverState::default();
            true
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CockpitWidgetHeaderAction {
    MoveToSlot(CockpitSlot),
    Close,
}

pub(crate) fn dispatch_cockpit_widget_header_action(
    hub: &mut controller::HubController,
    widget: CompanionWidget,
    action: CockpitWidgetHeaderAction,
) {
    match action {
        CockpitWidgetHeaderAction::MoveToSlot(target_slot) => {
            let _ = hub.move_cockpit_widget(widget, target_slot);
        }
        CockpitWidgetHeaderAction::Close => {
            let _ = hub.set_cockpit_widget_open(widget, false);
        }
    }
}

pub(crate) fn is_call_chat_system_event(line: &xbabel_core::ChatLine) -> bool {
    if line.deleted || !line.parts.is_empty() {
        return false;
    }
    let body = line.body.trim();
    const PREFIXES: [&str; 8] = [
        "Besprechung gestartet",
        "Besprechung beendet",
        "Anruf gestartet",
        "Anruf beendet",
        "Meeting started",
        "Meeting ended",
        "Call started",
        "Call ended",
    ];
    PREFIXES.iter().any(|prefix| body.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::{MediaStageSection, media_stage_sections};
    use crate::controller;
    use xbabel_core::{AccountId, VideoKey};

    #[test]
    fn media_stage_places_compact_camera_strip_above_shared_screen() {
        let tile = controller::CallRemoteTile {
            participant_id: "8:orgid:ada".into(),
            display_name: "Ada Lovelace".into(),
            origin_mark: None,
            image: None,
            video_key: VideoKey::Participant("8:orgid:ada".into()),
            has_video: true,
            muted: None,
            dominant_speaker: false,
            reaction: None,
        };
        let sharing_vm = controller::CallStageViewModel {
            account_id: AccountId("teams-org".into()),
            layout: controller::CallStageLayout::CameraStripAboveShare,
            remote_tiles: vec![tile.clone()],
            shared_screen: Some(controller::CallSharedScreenStage {
                video_key: VideoKey::Screen,
                sharer_name: "Ada Lovelace".into(),
                is_local: false,
            }),
            self_view_pip: None,
        };
        assert_eq!(
            media_stage_sections(&sharing_vm),
            vec![
                MediaStageSection::CompactCameraStrip,
                MediaStageSection::LargeSharedScreen,
            ]
        );

        let idle_vm = controller::CallStageViewModel {
            account_id: AccountId("teams-org".into()),
            layout: controller::CallStageLayout::TileGrid,
            remote_tiles: vec![tile],
            shared_screen: None,
            self_view_pip: None,
        };
        assert_eq!(
            media_stage_sections(&idle_vm),
            vec![MediaStageSection::CameraTileGrid]
        );
    }

    #[test]
    fn a_call_without_any_camera_shows_the_participants_as_a_compact_strip() {
        let tile = controller::CallRemoteTile {
            participant_id: "8:orgid:ada".into(),
            display_name: "Ada Lovelace".into(),
            origin_mark: None,
            image: None,
            video_key: VideoKey::Participant("8:orgid:ada".into()),
            has_video: false,
            muted: None,
            dominant_speaker: false,
            reaction: None,
        };
        let audio_vm = controller::CallStageViewModel {
            account_id: AccountId("teams-org".into()),
            layout: controller::CallStageLayout::TileGrid,
            remote_tiles: vec![tile],
            shared_screen: None,
            self_view_pip: None,
        };

        assert_eq!(
            media_stage_sections(&audio_vm),
            vec![MediaStageSection::CompactCameraStrip]
        );
    }

    #[test]
    fn a_stage_of_only_the_compact_strip_leaves_the_height_to_the_widgets() {
        use super::{StageHeight, stage_height};

        assert_eq!(
            stage_height(&[MediaStageSection::CompactCameraStrip]),
            StageHeight::Strip
        );
    }

    #[test]
    fn a_stage_with_a_shared_screen_is_as_tall_as_the_shared_frame() {
        use super::{StageHeight, stage_height};

        assert_eq!(
            stage_height(&[
                MediaStageSection::CompactCameraStrip,
                MediaStageSection::LargeSharedScreen,
            ]),
            StageHeight::SharedFrame
        );
    }

    #[test]
    fn call_health_status_role_maps_network_level_and_audio_button_caption_tracks_mode() {
        use super::{audio_button_caption, call_health_status_role};
        use crate::surface::StatusRole;
        use xbabel_core::{NetworkLevel, NoiseSuppression};

        assert_eq!(call_health_status_role(NetworkLevel::Good), None);
        assert_eq!(
            call_health_status_role(NetworkLevel::Poor),
            Some(StatusRole::Warning)
        );
        assert_eq!(
            call_health_status_role(NetworkLevel::Bad),
            Some(StatusRole::Error)
        );

        let popover = |selected: NoiseSuppression| controller::CallAudioPopoverState {
            button_label: "Audio",
            noise_heading: "Rauschunterdrückung",
            noise_options: [
                controller::CallNoiseOption {
                    mode: NoiseSuppression::Auto,
                    label: "Auto (DeepFilterNet3)",
                    selected: selected == NoiseSuppression::Auto,
                },
                controller::CallNoiseOption {
                    mode: NoiseSuppression::Low,
                    label: "Low (WebRTC NS)",
                    selected: selected == NoiseSuppression::Low,
                },
                controller::CallNoiseOption {
                    mode: NoiseSuppression::Off,
                    label: "Off (Musikmodus)",
                    selected: selected == NoiseSuppression::Off,
                },
            ],
            microphone_heading: "Mikrofon",
            inputs: Vec::new(),
            speaker_heading: "Lautsprecher",
            outputs: Vec::new(),
            refresh_label: "Geräte aktualisieren",
        };
        assert_eq!(
            audio_button_caption(&popover(NoiseSuppression::Auto)),
            "Audio · Auto"
        );
        assert_eq!(
            audio_button_caption(&popover(NoiseSuppression::Low)),
            "Audio · Low"
        );
        assert_eq!(
            audio_button_caption(&popover(NoiseSuppression::Off)),
            "Audio · Off"
        );
    }

    #[test]
    fn call_dock_button_icons_reflect_mute_camera_and_share_states() {
        use super::call_dock_button_icons;
        use crate::surface::LucideIcon;

        let unmuted_cam_on_idle = call_dock_button_icons(false, true, false);
        assert_eq!(unmuted_cam_on_idle.mic, LucideIcon::Mic);
        assert!(!unmuted_cam_on_idle.mic_muted_tint);
        assert_eq!(unmuted_cam_on_idle.audio_chevron, LucideIcon::ChevronUp);
        assert_eq!(unmuted_cam_on_idle.camera, LucideIcon::Video);
        assert_eq!(unmuted_cam_on_idle.camera_chevron, LucideIcon::ChevronUp);
        assert_eq!(unmuted_cam_on_idle.share, LucideIcon::MonitorUp);
        assert!(!unmuted_cam_on_idle.share_live_dot);
        assert_eq!(unmuted_cam_on_idle.hangup, LucideIcon::PhoneOff);

        let muted_cam_off_sharing = call_dock_button_icons(true, false, true);
        assert_eq!(muted_cam_off_sharing.mic, LucideIcon::MicOff);
        assert!(muted_cam_off_sharing.mic_muted_tint);
        assert_eq!(muted_cam_off_sharing.camera, LucideIcon::VideoOff);
        assert!(muted_cam_off_sharing.share_live_dot);
    }

    fn active_org_call_hub() -> (controller::HubController, AccountId) {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{
            ContextKind, ConversationKind, ConversationSummary, ProviderKind, SharePicker,
        };
        use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = controller::HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(org.clone(), FakeOrgCallTransport::recording(log))
                .with_share_picker(SharePicker::Portal),
        );
        hub.refresh_live_inbox();
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        (hub, org)
    }

    #[test]
    fn call_dock_toggle_mute_flips_hub_call_mute_state() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState::default();
        assert!(!hub.is_call_muted());

        dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleMute);
        assert!(hub.is_call_muted());

        dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleMute);
        assert!(!hub.is_call_muted());
    }

    #[test]
    fn call_dock_audio_popover_opens_audio_menu_and_closes_sibling_popovers() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: false,
            camera_open: true,
            share_open: true,
            people_open: true,
        };

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleAudioPopover,
        );
        assert!(popovers.audio_open);
        assert!(!popovers.camera_open);
        assert!(!popovers.share_open);
        assert!(!popovers.people_open);
        assert!(!hub.call_audio_popover_state().noise_options.is_empty());

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleAudioPopover,
        );
        assert!(!popovers.audio_open);
    }

    #[test]
    fn call_dock_camera_toggle_updates_hub_camera_state() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState::default();
        assert!(!hub.active_call_camera());

        let sync =
            dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleCamera);
        assert!(sync);
        assert!(hub.active_call_camera());

        let sync =
            dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleCamera);
        assert!(sync);
        assert!(!hub.active_call_camera());
    }

    #[test]
    fn call_dock_camera_picker_opens_and_closes_sibling_popovers() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: true,
            camera_open: false,
            share_open: true,
            people_open: true,
        };

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleCameraPicker,
        );
        assert!(popovers.camera_open);
        assert!(!popovers.audio_open);
        assert!(!popovers.share_open);
        assert!(!popovers.people_open);
        assert!(!hub.call_camera_picker_options().is_empty());

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleCameraPicker,
        );
        assert!(!popovers.camera_open);
    }

    #[test]
    fn call_dock_screen_share_toggles_picker_when_idle_and_stops_when_sharing() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};
        use xbabel_core::ShareKind;

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: true,
            camera_open: true,
            share_open: false,
            people_open: true,
        };

        let sync = dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleScreenShare,
        );
        assert!(!sync);
        assert!(popovers.share_open);
        assert!(!popovers.audio_open);
        assert!(!popovers.camera_open);
        assert!(!popovers.people_open);

        hub.start_portal_screen_share(&org, ShareKind::Screen)
            .expect("start portal share");
        assert!(hub.call_share_toolbar_state().sharing);

        let sync = dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleScreenShare,
        );
        assert!(sync);
        assert!(!popovers.share_open);
        assert!(!hub.call_share_toolbar_state().sharing);
    }

    #[test]
    fn call_dock_hangup_ends_active_call_and_closes_popovers() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: true,
            camera_open: true,
            share_open: true,
            people_open: true,
        };
        assert!(hub.call_banner().is_some());

        let sync = dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::HangUp);
        assert!(sync);
        assert!(!popovers.audio_open);
        assert!(!popovers.camera_open);
        assert!(!popovers.share_open);
        assert!(!popovers.people_open);
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn cockpit_row_and_tile_grid_stretch_so_no_empty_band_sits_above_the_participants() {
        use gpui_kit::{AlignItems, Styled as _};

        let mut row = super::cockpit_workspace_row();
        assert_eq!(row.style().align_items, Some(AlignItems::Stretch));
        let mut grid = super::camera_tile_grid();
        assert_eq!(grid.style().align_items, Some(AlignItems::Stretch));
    }

    #[test]
    fn camera_strip_mode_selects_video_tiles_compact_chips_or_collapsed() {
        use super::{CameraStripMode, camera_strip_mode};

        assert_eq!(camera_strip_mode(true, false), CameraStripMode::VideoTiles);
        assert_eq!(
            camera_strip_mode(false, false),
            CameraStripMode::CompactChips
        );
        assert_eq!(camera_strip_mode(true, true), CameraStripMode::Collapsed);
        assert_eq!(camera_strip_mode(false, true), CameraStripMode::Collapsed);
    }

    #[test]
    fn cockpit_widget_header_slot_icon_and_close_actions_move_swap_and_close_widgets() {
        use super::{CockpitWidgetHeaderAction, dispatch_cockpit_widget_header_action};
        use xbabel_core::{CockpitSlot, CompanionWidget};

        let (mut hub, _org) = active_org_call_hub();
        dispatch_cockpit_widget_header_action(
            &mut hub,
            CompanionWidget::Chat,
            CockpitWidgetHeaderAction::MoveToSlot(CockpitSlot::RightTop),
        );
        let swapped = hub.call_cockpit_view();
        assert_eq!(
            swapped.right_top.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Chat)
        );
        assert_eq!(
            swapped.bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Mails)
        );

        dispatch_cockpit_widget_header_action(
            &mut hub,
            CompanionWidget::Chat,
            CockpitWidgetHeaderAction::Close,
        );
        let closed = hub.call_cockpit_view();
        assert!(closed.right_top.is_none());
    }

    #[test]
    fn call_chat_system_event_classifier_detects_lifecycle_lines_only() {
        use super::is_call_chat_system_event;
        use xbabel_core::ChatLine;

        for body in [
            "Besprechung gestartet",
            "Besprechung beendet (5 Min. 12 Sek.)",
            "Anruf gestartet",
            "Anruf beendet",
            "Meeting started",
            "Meeting ended (10m)",
            "Call started",
            "Call ended",
        ] {
            assert!(
                is_call_chat_system_event(&ChatLine::plain("sys", body)),
                "expected system event for `{body}`"
            );
        }

        assert!(!is_call_chat_system_event(&ChatLine::plain(
            "msg",
            "Kannst du meinen Bildschirm sehen?"
        )));
        let mut deleted = ChatLine::plain("del", "Besprechung gestartet");
        deleted.deleted = true;
        assert!(!is_call_chat_system_event(&deleted));
    }
}
