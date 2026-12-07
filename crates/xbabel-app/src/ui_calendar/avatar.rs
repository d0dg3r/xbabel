use super::*;

/// Parameters for rendering a shared Obsidian Craft avatar or team/channel logo.
pub(crate) struct ObsidianAvatarProps<'a> {
    pub image: Option<&'a str>,
    pub initials: String,
    pub shape: surface::AvatarShape,
    pub size: Pixels,
    pub text_size: Pixels,
    pub bg_override: Option<Rgba>,
    pub border_override: Option<Rgba>,
    pub text_color_override: Option<Rgba>,
}

/// Shared Obsidian Craft avatar/logo renderer.
///
/// Renders the real image (local cached file or remote URL) with `ObjectFit::Cover`,
/// matching shape clipping (`Circle` → full circle, `Squircle` → `6px` corner radius),
/// and a 1px hairline border; falls back cleanly to a styled monogram when no valid
/// image source is available.
pub(crate) fn obsidian_avatar(props: ObsidianAvatarProps<'_>) -> AnyElement {
    let tokens = surface::avatar_surface_tokens(props.shape);
    let bg = props
        .bg_override
        .unwrap_or_else(|| surface_rgba(tokens.fallback_bg));
    let border = props
        .border_override
        .unwrap_or_else(|| surface_rgba(tokens.border_color));
    let text_color = props
        .text_color_override
        .unwrap_or_else(|| surface_rgba(tokens.monogram_text));

    let container = div()
        .size(props.size)
        .flex_none()
        .overflow_hidden()
        .bg(bg)
        .border_1()
        .border_color(border);

    let container = match tokens.corner_radius {
        surface::AvatarCornerRadius::Full => container.rounded_full(),
        surface::AvatarCornerRadius::Px(radius) => container.rounded(px(f32::from(radius))),
    };

    match surface::resolve_avatar_source(props.image) {
        surface::AvatarSource::LocalFile(path) => container
            .child(img(path).size_full().object_fit(ObjectFit::Cover))
            .into_any_element(),
        surface::AvatarSource::RemoteUrl(url) => container
            .child(img(url).size_full().object_fit(ObjectFit::Cover))
            .into_any_element(),
        surface::AvatarSource::Monogram => container
            .flex()
            .items_center()
            .justify_center()
            .font_family("Inter")
            .text_size(props.text_size)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(text_color)
            .child(props.initials)
            .into_any_element(),
    }
}
