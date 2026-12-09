use super::*;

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

pub fn drafts_obsidian_surface() -> DraftsObsidianSurface {
    DraftsObsidianSurface {
        list_panel_bg: ObsidianElevation::Panel.color(),
        preview_card_bg: ObsidianElevation::Elevated.color(),
        border_subtle: ObsidianBorder::Subtle.color(),
        border_default: ObsidianBorder::Default.color(),
    }
}

/// Readable width cap for **DraftProposal** preview body (Variant B stage fill + measure).
pub fn drafts_preview_content_max_measure_px() -> u16 {
    content_max_measure_column_cap_px()
}

/// The **Context** filter note under the **Drafts** header: muted meta text, not a link colour.
pub fn drafts_filter_note() -> TypeRole {
    TypeRole {
        family: "Inter",
        weight: 400,
        size_px: 12,
        color: ObsidianText::Muted.color(),
    }
}

/// How tall the **Drafts** preview card is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftsPreviewCardHeight {
    /// Only as tall as its content; the column keeps the rest empty.
    Content,
}

/// The **Drafts** preview card hugs its content instead of stretching to the column height.
pub fn drafts_preview_card_height() -> DraftsPreviewCardHeight {
    DraftsPreviewCardHeight::Content
}
