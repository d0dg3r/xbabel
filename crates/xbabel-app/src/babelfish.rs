//! Babelfish Hub seams: opt-in gate + LLM wiring (ADR-0013).

use xbabel_babelfish::BabelfishError;
use xbabel_core::{ContextFilter, ContextKind, DraftProposal};
use xbabel_store::HubConfig;

/// Whether Hub UI may show Babelfish actions (rail, Summary/Translate).
///
/// Default-off: only true when Settings has Babelfish enabled.
pub fn babelfish_actions_visible(config: &HubConfig) -> bool {
    config.babelfish.enabled
}

/// Map Hub's active **Context** filter to the single Context MCP tools expose.
///
/// `All` falls back to Work (MCP `get_selected_context` returns one id).
pub fn mcp_selected_context(filter: ContextFilter) -> ContextKind {
    match filter {
        ContextFilter::Personal => ContextKind::Personal,
        ContextFilter::Work | ContextFilter::All => ContextKind::Work,
    }
}

/// UI outcome for Summary/Translate — never silently drop LLM errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BabelfishUiOutcome {
    DraftCreated { draft_id: String },
    Failed { message: String },
}

pub fn babelfish_ui_outcome(
    result: Result<DraftProposal, BabelfishError>,
) -> BabelfishUiOutcome {
    match result {
        Ok(draft) => BabelfishUiOutcome::DraftCreated {
            draft_id: draft.id,
        },
        Err(err) => BabelfishUiOutcome::Failed {
            message: err.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AccountId, DraftProposalKind};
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

    #[test]
    fn mcp_selected_context_maps_hub_personal_filter() {
        assert_eq!(
            mcp_selected_context(ContextFilter::Personal),
            ContextKind::Personal
        );
    }

    #[test]
    fn mcp_selected_context_maps_work_and_all_to_work() {
        assert_eq!(mcp_selected_context(ContextFilter::Work), ContextKind::Work);
        assert_eq!(mcp_selected_context(ContextFilter::All), ContextKind::Work);
    }

    #[test]
    fn babelfish_ui_outcome_surfaces_llm_error_message() {
        let outcome = babelfish_ui_outcome(Err(BabelfishError::new("Ollama unreachable")));
        assert_eq!(
            outcome,
            BabelfishUiOutcome::Failed {
                message: "Ollama unreachable".into()
            }
        );
    }

    #[test]
    fn babelfish_ui_outcome_returns_draft_id_on_success() {
        let draft = DraftProposal {
            id: "draft-ok".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: AccountId("acc".into()),
            conversation_id: None,
            body: "hi".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        };
        let outcome = babelfish_ui_outcome(Ok(draft));
        assert_eq!(
            outcome,
            BabelfishUiOutcome::DraftCreated {
                draft_id: "draft-ok".into()
            }
        );
    }
}
