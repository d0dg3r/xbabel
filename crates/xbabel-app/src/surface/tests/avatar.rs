use super::*;

#[test]
fn avatar_shape_circle_uses_full_round_and_squircle_uses_6px_radius() {
    let circle = avatar_surface_tokens(AvatarShape::Circle);
    assert_eq!(circle.shape, AvatarShape::Circle);
    assert_eq!(circle.corner_radius, AvatarCornerRadius::Full);
    assert_eq!(circle.border_color, ObsidianBorder::Default.color());
    assert_eq!(circle.monogram_text, ObsidianText::Primary.color());

    let squircle = avatar_surface_tokens(AvatarShape::Squircle);
    assert_eq!(squircle.shape, AvatarShape::Squircle);
    assert_eq!(squircle.corner_radius, AvatarCornerRadius::Px(6));
    assert_eq!(squircle.border_color, ObsidianBorder::Default.color());
    assert_eq!(squircle.monogram_text, ObsidianText::Primary.color());
}

#[test]
fn resolve_avatar_source_returns_local_file_for_existing_path() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("ada.png");
    std::fs::write(&file, b"png").expect("write avatar file");

    let resolved = resolve_avatar_source(Some(file.to_str().expect("utf8 path")));
    assert_eq!(resolved, AvatarSource::LocalFile(file));
}

#[test]
fn resolve_avatar_source_returns_remote_url_for_http_and_https() {
    assert_eq!(
        resolve_avatar_source(Some("https://cdn.example.com/ada.jpg")),
        AvatarSource::RemoteUrl("https://cdn.example.com/ada.jpg".to_string())
    );
    assert_eq!(
        resolve_avatar_source(Some("  http://cdn.example.com/team.png  ")),
        AvatarSource::RemoteUrl("http://cdn.example.com/team.png".to_string())
    );
}

#[test]
fn resolve_avatar_source_falls_back_to_monogram_when_missing_or_empty() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("does-not-exist.png");
    assert_eq!(resolve_avatar_source(None), AvatarSource::Monogram);
    assert_eq!(resolve_avatar_source(Some("")), AvatarSource::Monogram);
    assert_eq!(resolve_avatar_source(Some("   ")), AvatarSource::Monogram);
    assert_eq!(
        resolve_avatar_source(Some(missing.to_str().expect("utf8 path"))),
        AvatarSource::Monogram
    );
    assert_eq!(
        resolve_avatar_source(Some(dir.path().to_str().expect("utf8 dir"))),
        AvatarSource::Monogram
    );
}

#[test]
fn monogram_extracts_initials_with_fallback() {
    assert_eq!(monogram("Jo Example"), "JE");
    assert_eq!(monogram("  Ada   Lovelace Byron "), "AL");
    assert_eq!(monogram("Ada"), "AD");
    assert_eq!(monogram("a"), "A");
    assert_eq!(monogram("   "), "?");
    assert_eq!(monogram(""), "?");
}

#[test]
fn shell_monogram_skips_dashes_and_marks_a_number_only_name() {
    assert_eq!(monogram("TH - Ich"), "TI");
    assert_eq!(monogram("+7 900 1234567"), "#");
}

#[test]
fn a_name_that_starts_with_an_ideograph_shows_that_one_character() {
    assert_eq!(monogram("王小明"), "王");
    assert_eq!(monogram("王小明 (David)"), "王");
    assert_eq!(monogram("山田 太郎"), "山");
    // The extension planes hold rare family names.
    assert_eq!(monogram("𠮷野家"), "𠮷");
}

#[test]
fn a_name_in_another_script_keeps_its_two_initials() {
    assert_eq!(monogram("David 王"), "D王");
    assert_eq!(monogram("Анна Каренина"), "АК");
    assert_eq!(monogram("김민수"), "김민");
}
