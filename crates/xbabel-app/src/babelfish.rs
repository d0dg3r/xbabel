//! Babelfish Hub seams: opt-in gate + LLM wiring (ADR-0013).

use xbabel_babelfish::FakeBabelfishLlm;
use xbabel_store::HubConfig;

/// Whether Hub UI may show Babelfish actions (rail, Summary/Translate).
///
/// Default-off: only true when Settings has Babelfish enabled.
pub fn babelfish_actions_visible(config: &HubConfig) -> bool {
    config.babelfish.enabled
}

#[allow(dead_code)]
fn ensure_fake_llm_available() -> FakeBabelfishLlm {
    FakeBabelfishLlm
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::BabelfishConfig;

    #[test]
    fn babelfish_actions_hidden_when_disabled_by_default() {
        let config = HubConfig::default();
        assert!(!babelfish_actions_visible(&config));
    }

    #[test]
    fn babelfish_actions_visible_when_enabled() {
        let config = HubConfig {
            babelfish: BabelfishConfig {
                enabled: true,
                ..BabelfishConfig::default()
            },
            ..HubConfig::default()
        };
        assert!(babelfish_actions_visible(&config));
    }
}
