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
