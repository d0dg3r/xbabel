/// Active or idle rail item, and the same states of the Context filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationState {
    Active,
    Inactive,
}

/// A chrome color. A wash keeps its alpha, so it is not a solid fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceColor {
    Opaque(u32),
    Wash(u32),
}

/// How the shell paints one rail item or one Context filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationPaint {
    pub background: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

/// Chrome the rail and the Context filter are allowed to paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeRole {
    Navy,
    QuietGoldTint,
    Text,
}

impl ChromeRole {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::Navy => SurfaceColor::Opaque(0x09_10_24),
            Self::QuietGoldTint => SurfaceColor::Wash(0xF5C5_4233),
            Self::Text => SurfaceColor::Opaque(0xF8_FA_FC),
        }
    }
}

pub fn rail_and_filter_chrome() -> &'static [ChromeRole] {
    &[
        ChromeRole::Navy,
        ChromeRole::QuietGoldTint,
        ChromeRole::Text,
    ]
}

fn chrome_color(role: ChromeRole) -> SurfaceColor {
    rail_and_filter_chrome()
        .iter()
        .copied()
        .find(|candidate| *candidate == role)
        .expect("rail and filter chrome")
        .color()
}

/// Type for rail labels and Context filter labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailCopy {
    pub family: &'static str,
    pub weight: u16,
    pub pad_x_px: u16,
    pub pad_y_px: u16,
    pub size_px: u16,
    pub line_px: u16,
}

pub fn inter_regular() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/Inter-Regular.ttf")
}

/// Ships beside the face. The shell loads the bytes; this text is the license.
#[allow(dead_code)]
pub fn inter_license() -> &'static str {
    include_str!("../../../assets/fonts/LICENSE.txt")
}

pub fn rail_and_filter_copy() -> RailCopy {
    RailCopy {
        family: "Inter",
        weight: 400,
        pad_x_px: 8,
        pad_y_px: 4,
        size_px: 13,
        line_px: 18,
    }
}

pub fn navigation(state: NavigationState) -> NavigationPaint {
    let text = chrome_color(ChromeRole::Text);
    match state {
        NavigationState::Active => NavigationPaint {
            background: Some(chrome_color(ChromeRole::QuietGoldTint)),
            text,
        },
        NavigationState::Inactive => NavigationPaint {
            background: None,
            text,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_navigation_is_a_quiet_gold_tint() {
        let paint = navigation(NavigationState::Active);
        assert_eq!(paint.background, Some(SurfaceColor::Wash(0xF5C5_4233)));
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn inactive_navigation_is_text_only() {
        let paint = navigation(NavigationState::Inactive);
        assert_eq!(paint.background, None);
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF8_FA_FC));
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
                SurfaceColor::Opaque(0x09_10_24),
                SurfaceColor::Wash(0xF5C5_4233),
                SurfaceColor::Opaque(0xF8_FA_FC),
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
    fn inter_ships_with_the_app_under_the_open_font_license() {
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
        assert!(inter_license().contains("SIL Open Font License"));
    }
}
