use std::path::PathBuf;

use super::*;

/// Resolved image source for an Obsidian Craft avatar or team/channel logo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AvatarSource {
    LocalFile(PathBuf),
    RemoteUrl(String),
    Monogram,
}

/// Resolve an optional avatar path or URL into a renderable [`AvatarSource`].
pub fn resolve_avatar_source(image: Option<&str>) -> AvatarSource {
    let Some(raw) = image.map(str::trim).filter(|value| !value.is_empty()) else {
        return AvatarSource::Monogram;
    };
    if raw.starts_with("https://") || raw.starts_with("http://") {
        return AvatarSource::RemoteUrl(raw.to_string());
    }
    let path = PathBuf::from(raw);
    if path.is_file() {
        return AvatarSource::LocalFile(path);
    }
    AvatarSource::Monogram
}

/// Shape of an Obsidian Craft avatar or team/channel logo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarShape {
    /// Person avatars render as a full circle (`rounded_full()`).
    Circle,
    /// Team and Channel logos render as a squircle (`6px` corner radius).
    Squircle,
}

/// Corner radius token for [`AvatarShape`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarCornerRadius {
    Full,
    Px(u16),
}

/// Shared Obsidian Craft surface tokens for avatars and team/channel logos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AvatarSurfaceTokens {
    pub shape: AvatarShape,
    pub corner_radius: AvatarCornerRadius,
    pub fallback_bg: SurfaceColor,
    pub border_color: SurfaceColor,
    pub monogram_text: SurfaceColor,
}

pub fn avatar_surface_tokens(shape: AvatarShape) -> AvatarSurfaceTokens {
    let corner_radius = match shape {
        AvatarShape::Circle => AvatarCornerRadius::Full,
        AvatarShape::Squircle => AvatarCornerRadius::Px(6),
    };
    AvatarSurfaceTokens {
        shape,
        corner_radius,
        fallback_bg: ObsidianElevation::Active.color(),
        border_color: ObsidianBorder::Default.color(),
        monogram_text: ObsidianText::Primary.color(),
    }
}
