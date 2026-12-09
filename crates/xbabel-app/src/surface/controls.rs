//! Shared Obsidian Craft controls: the on/off switch, the segmented control, and the row card.
//!
//! Geometry and token roles live here, headless; `ui_calendar/{switch,segmented,row_card}.rs`
//! paint them. Sibling of `surface/mod.rs`, which sits near the 1200-line ceiling.

use super::*;

/// Pixel geometry of the shared on/off switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwitchGeometry {
    pub track_width_px: u16,
    pub track_height_px: u16,
    pub thumb_px: u16,
    pub thumb_inset_px: u16,
}

pub fn switch_geometry() -> SwitchGeometry {
    SwitchGeometry {
        track_width_px: 28,
        track_height_px: 16,
        thumb_px: 12,
        thumb_inset_px: 2,
    }
}

/// The two states of the shared switch. A choice between values is never a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchState {
    On,
    Off,
}

/// Pointer and keyboard state of a shared control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlInteraction {
    Rest,
    Hover,
    Focus,
}

/// Token roles of the shared switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwitchPaint {
    pub track_bg: SurfaceColor,
    pub thumb_bg: SurfaceColor,
    pub border: SurfaceColor,
    pub focus_ring: Option<SurfaceColor>,
}

pub fn switch_paint(state: SwitchState, interaction: ControlInteraction) -> SwitchPaint {
    let hover = interaction == ControlInteraction::Hover;
    let focus_ring = control_focus_ring(interaction);
    match state {
        SwitchState::On => SwitchPaint {
            track_bg: if hover {
                ObsidianAccent::ChampagneHover.color()
            } else {
                ObsidianAccent::Champagne.color()
            },
            thumb_bg: ObsidianAccent::OnChampagne.color(),
            border: ObsidianAccent::Champagne.color(),
            focus_ring,
        },
        SwitchState::Off => SwitchPaint {
            track_bg: ObsidianElevation::Active.color(),
            thumb_bg: ObsidianText::Secondary.color(),
            border: if hover {
                ObsidianBorder::Strong.color()
            } else {
                ObsidianBorder::Default.color()
            },
            focus_ring,
        },
    }
}

/// Keyboard focus draws the accent border as a ring; rest and hover draw none.
fn control_focus_ring(interaction: ControlInteraction) -> Option<SurfaceColor> {
    (interaction == ControlInteraction::Focus).then(|| ObsidianAccent::Border.color())
}

/// Pixel geometry of the shared segmented control: segments sit inside a recessed track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentedGeometry {
    pub height_px: u16,
    pub track_inset_px: u16,
    pub segment_padding_x_px: u16,
    pub track_radius_px: u16,
    pub segment_radius_px: u16,
}

pub fn segmented_geometry() -> SegmentedGeometry {
    SegmentedGeometry {
        height_px: 26,
        track_inset_px: 2,
        segment_padding_x_px: 10,
        track_radius_px: 7,
        segment_radius_px: 5,
    }
}

/// Track behind the segments of the shared segmented control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentedTrackPaint {
    pub background: SurfaceColor,
    pub border: SurfaceColor,
}

pub fn segmented_track_paint() -> SegmentedTrackPaint {
    SegmentedTrackPaint {
        background: ObsidianElevation::Input.color(),
        border: ObsidianBorder::Subtle.color(),
    }
}

/// Token roles of one segment: the active value is raised, the others sit on the track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentPaint {
    pub background: Option<SurfaceColor>,
    pub border: Option<SurfaceColor>,
    pub hover_background: Option<SurfaceColor>,
    pub text: SurfaceColor,
    pub weight: u16,
}

pub fn segment_paint(state: NavigationState) -> SegmentPaint {
    match state {
        NavigationState::Active => SegmentPaint {
            background: Some(ObsidianElevation::Active.color()),
            border: Some(ObsidianBorder::Default.color()),
            hover_background: None,
            text: ObsidianText::Primary.color(),
            weight: 500,
        },
        NavigationState::Inactive => SegmentPaint {
            background: None,
            border: None,
            hover_background: Some(ObsidianElevation::SubtleHover.color()),
            text: ObsidianText::Secondary.color(),
            weight: 400,
        },
    }
}
