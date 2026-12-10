//! The Hub's asset source: bundled Obsidian Craft Lucide SVGs, the xbabel mark, and
//! `gpui_kit::assets::AllAssets`.

use gpui_kit::{AssetSource, Result, SharedString};

use crate::surface;

/// Combined asset source: bundled Obsidian Craft Lucide SVGs + `gpui_kit::assets::AllAssets`.
pub(crate) struct HubAssets;

impl AssetSource for HubAssets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if path == "icons/xbabel-mark.svg" {
            return Ok(Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../../../assets/icons/xbabel-mark.svg"
            ))));
        }
        if let Some(icon) = surface::LucideIcon::all()
            .into_iter()
            .find(|icon| icon.asset_path() == path)
        {
            return Ok(Some(std::borrow::Cow::Borrowed(icon.svg_bytes())));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut entries = gpui_kit::assets::AllAssets.list(path)?;
        for icon in surface::LucideIcon::all() {
            let asset_path = icon.asset_path();
            if asset_path.starts_with(path) {
                entries.push(SharedString::from(asset_path));
            }
        }
        Ok(entries)
    }
}

/// Lucide bundle the Hub registers so rail glyphs and bundled Obsidian Craft Lucide SVGs resolve.
pub(crate) fn hub_assets() -> HubAssets {
    HubAssets
}

#[cfg(test)]
mod hub_assets_tests {
    use gpui_kit::AssetSource;

    use super::hub_assets;

    #[test]
    fn hub_assets_include_rail_phone_and_message_square() {
        let assets = hub_assets();
        assert!(
            assets
                .load("icons/phone.svg")
                .ok()
                .flatten()
                .is_some_and(|bytes| !bytes.is_empty()),
            "icons/phone.svg missing from Hub assets"
        );
        assert!(
            assets
                .load("icons/message-square.svg")
                .ok()
                .flatten()
                .is_some_and(|bytes| !bytes.is_empty()),
            "icons/message-square.svg missing from Hub assets"
        );
    }

    #[test]
    fn hub_assets_resolve_bundled_lucide_svg_icons() {
        let assets = hub_assets();
        for icon in crate::surface::LucideIcon::all() {
            let bytes = assets
                .load(icon.asset_path())
                .ok()
                .flatten()
                .unwrap_or_else(|| panic!("{} missing from Hub assets", icon.asset_path()));
            assert_eq!(bytes.as_ref(), icon.svg_bytes());
        }
    }
}
