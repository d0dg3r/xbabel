use super::*;

#[test]
fn shell_geometry_drafts_list_width_matches_variant_b_spike() {
    assert_eq!(shell_geometry().drafts_list_width_px, 300);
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
fn drafts_obsidian_surface_uses_panel_list_elevated_preview_and_hairline_borders() {
    let drafts = drafts_obsidian_surface();
    assert_eq!(drafts.list_panel_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(drafts.preview_card_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(drafts.border_subtle, ObsidianBorder::Subtle.color());
    assert_eq!(drafts.border_default, ObsidianBorder::Default.color());
}

#[test]
fn drafts_context_filter_note_is_muted_meta_text() {
    let note = drafts_filter_note();
    assert_eq!(note.family, "Inter");
    assert_eq!(note.weight, 400);
    assert_eq!(note.size_px, 12);
    assert_eq!(note.color, SurfaceColor::Opaque(0x63_6B_78));
}

#[test]
fn drafts_preview_card_is_as_tall_as_its_content() {
    assert_eq!(
        drafts_preview_card_height(),
        DraftsPreviewCardHeight::Content
    );
}
