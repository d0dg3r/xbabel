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
