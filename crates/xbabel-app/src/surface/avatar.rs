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

/// The one monogram rule for every avatar: initials from the first two words, and dashes,
/// digits, and symbols never count as a word. A name with digits but no letter (a phone
/// number) shows «#»; a name with neither shows «?». A name that starts with a Chinese or
/// Japanese ideograph shows that one: it stands for a whole word.
pub fn monogram(name: &str) -> String {
    let words: Vec<Vec<char>> = name
        .split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|c| c.is_alphabetic())
                .collect::<Vec<_>>()
        })
        .filter(|letters| !letters.is_empty())
        .collect();
    let initials: String = match words.as_slice() {
        [] if name.chars().any(|c| c.is_ascii_digit()) => return "#".to_string(),
        [] => return "?".to_string(),
        [first, ..] if is_ideograph(first[0]) => return first[0].to_string(),
        [only] => only.iter().take(2).collect(),
        [first, second, ..] => [first[0], second[0]].iter().collect(),
    };
    initials.to_uppercase()
}

/// The unified and compatibility CJK ideographs, with their extension planes. Kana and Hangul
/// spell sounds and are none.
fn is_ideograph(c: char) -> bool {
    matches!(c,
        '\u{3400}'..='\u{4DBF}'
        | '\u{4E00}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{20000}'..='\u{2FA1F}'
        | '\u{30000}'..='\u{323AF}')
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
