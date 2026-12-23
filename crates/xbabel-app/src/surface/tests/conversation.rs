use super::*;

fn lines(n: usize) -> String {
    (1..=n)
        .map(|i| format!("Zeile {i}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_message_folds_after_twelve_rendered_lines() {
    assert_eq!(stream_message_fold().max_lines, 12);
    assert!(!stream_message_folds(&lines(12)));
    assert!(stream_message_folds(&lines(13)));
}

#[test]
fn a_stream_image_fits_480_by_360_at_its_own_aspect_ratio() {
    assert_eq!(stream_image_size(1920, 1080), (480.0, 270.0));
    assert_eq!(stream_image_size(1080, 1920), (202.5, 360.0));
    assert_eq!(stream_image_size(200, 100), (200.0, 100.0));
}

#[test]
fn translate_header_icon_is_the_lucide_languages_glyph() {
    assert!(LucideIcon::all().contains(&LucideIcon::Languages));
    assert_eq!(
        LucideIcon::Languages.asset_path(),
        "icons/lucide/languages.svg"
    );
    assert!(
        LucideIcon::Languages
            .svg_str()
            .contains("stroke-width=\"1.5\"")
    );
}

use ConversationHeaderAction::{Call, Inspector, Mails, Summary, Translate, Video};

const HEADER_ACTIONS: [ConversationHeaderAction; 6] =
    [Call, Video, Summary, Translate, Mails, Inspector];

/// Room the title gets in `layout`: the header without padding, back, avatar, gaps and buttons.
fn header_title_room(header_width: f32, layout: &ConversationHeaderLayout) -> f32 {
    let buttons = layout.direct.len() + usize::from(!layout.menu.is_empty());
    let buttons_width = buttons as f32 * 32. - 6.;
    header_width - 2. * layout.pad_px - (26. + 10. + 30. + 10.) - 12. - buttons_width
}

/// The header at the smallest window with list and inspector open. The workspace box stands
/// inset from the right window edge and has a 1 px border on both sides.
fn smallest_header_width() -> f32 {
    f32::from(min_window_size().width_px)
        - f32::from(icon_rail_width_px())
        - f32::from(inset_workspace_geometry().workspace_inset_right_px)
        - 2.
        - f32::from(chat_list_pane_geometry().width_px)
        - f32::from(context_inspector_surface().width_px)
}

#[test]
fn a_wide_conversation_header_shows_every_action_directly() {
    let layout = conversation_header_layout(900., 400., &HEADER_ACTIONS);
    assert_eq!(layout.direct, HEADER_ACTIONS);
    assert_eq!(layout.menu, []);
    assert_eq!(layout.pad_px, 20.);
}

#[test]
fn the_title_keeps_160_px_at_every_header_width_the_window_allows() {
    let smallest = smallest_header_width();
    assert_eq!(smallest, 358.);
    for width in smallest as u16..1400 {
        let layout = conversation_header_layout(f32::from(width), 500., &HEADER_ACTIONS);
        let room = header_title_room(f32::from(width), &layout);
        assert!(room >= 160., "{room} px at {width}: {layout:?}");
        assert!(layout.direct.starts_with(&[Call, Video]), "{width}");
    }
}

#[test]
fn babelfish_moves_first_then_mails_then_the_inspector_switch() {
    let mut menus: Vec<Vec<ConversationHeaderAction>> = Vec::new();
    for width in (300..900).rev() {
        let menu = conversation_header_layout(width as f32, 500., &HEADER_ACTIONS).menu;
        if menus.last() != Some(&menu) {
            menus.push(menu);
        }
    }
    assert_eq!(
        menus,
        [
            vec![],
            vec![Summary, Translate],
            vec![Summary, Translate, Mails],
            vec![Summary, Translate, Mails, Inspector],
        ]
    );
}

#[test]
fn a_short_title_needs_only_its_own_width() {
    let width = 128. + 186. + 80.;
    assert_eq!(
        conversation_header_layout(width, 80., &HEADER_ACTIONS).menu,
        []
    );
    assert_eq!(
        conversation_header_layout(width, 81., &HEADER_ACTIONS).menu,
        [Summary, Translate]
    );
}

#[test]
fn a_menu_never_holds_one_action_alone() {
    for width in 200..900 {
        let layout =
            conversation_header_layout(width as f32, 500., &[Call, Video, Mails, Inspector]);
        assert_ne!(layout.menu.len(), 1, "{width}: a menu button saves nothing");
    }
}
