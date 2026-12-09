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
