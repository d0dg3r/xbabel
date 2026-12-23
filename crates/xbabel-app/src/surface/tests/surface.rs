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
fn content_max_measure_cap_is_shared_across_reading_surfaces() {
    let cap = content_max_measure_column_cap_px();
    assert_eq!(cap, 920);
    assert_eq!(drafts_preview_content_max_measure_px(), cap);
    assert_eq!(conversation_transcript().content_max_measure_px, cap);
    assert_eq!(calls_idle_arrangement().main_max_measure_px, cap);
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
fn stage_header_scroll_ownership_is_never() {
    assert_eq!(
        shell_chrome_scroll_ownership(ShellChromeScrollRegion::StageHeader),
        VerticalScrollOwnership::Never,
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
        0x00, b'S', 0x00, b'e', 0x00, b'm', 0x00, b'i', 0x00, b'B', 0x00, b'o', 0x00, b'l', 0x00,
        b'd',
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
fn sending_a_chat_is_the_filled_gold_commit() {
    let paint = paint_actions(&[ShellAction::Send]);
    assert_eq!(paint.len(), 1);
    assert_eq!(paint[0].action, ShellAction::Send);
    assert_eq!(paint[0].background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    assert_eq!(paint[0].text, ChromeRole::Navy.color());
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
fn the_colours_of_a_code_block_cover_its_source_without_a_gap() {
    let source = "if ok {\n    grüße();\n}";
    let colours = code_syntax_colours(source, Some("rust"));
    let covered: String = colours
        .iter()
        .map(|(range, _)| &source[range.clone()])
        .collect();
    assert_eq!(covered, source);
    assert_eq!(code_syntax_colours(source, None), []);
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
    let paints = message_column_actions(&[MessageColumnAction::Other, MessageColumnAction::Other]);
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
fn inter_semibold_ships_with_the_app() {
    let bytes = inter_semibold();
    assert!(bytes.len() > 20_000);
    let magic = &bytes[..4];
    assert!(
        magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
        "bundled face is an OpenType font"
    );
    let semibold_utf16_be = [
        0x00, b'S', 0x00, b'e', 0x00, b'm', 0x00, b'i', 0x00, b'B', 0x00, b'o', 0x00, b'l', 0x00,
        b'd',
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
        0x00, b'J', 0x00, b'e', 0x00, b't', 0x00, b'B', 0x00, b'r', 0x00, b'a', 0x00, b'i', 0x00,
        b'n', 0x00, b's',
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
            icon.asset_path().starts_with("icons/lucide/") && icon.asset_path().ends_with(".svg"),
            "{icon:?} asset path must live under icons/lucide/*.svg"
        );
    }
    assert!(lucide_license().contains("ISC License"));
}

#[test]
fn call_actions_paint_a_hover_wash_distinct_from_the_resting_fill() {
    let paints = paint_actions(&[
        ShellAction::Answer,
        ShellAction::Reject,
        ShellAction::Hangup,
        ShellAction::Mute,
    ]);
    assert!(
        paints
            .iter()
            .all(|paint| paint.hover.is_some() && paint.hover != paint.background),
        "call buttons need a hover wash that is not the resting fill, got {paints:?}"
    );
}
