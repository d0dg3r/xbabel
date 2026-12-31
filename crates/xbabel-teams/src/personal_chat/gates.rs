//! The visible gates of the Teams Personal **Provider**: a surface nobody has proven against
//! `teams.live.com` fails openly.

use chatsvc::personal::{PersonalOperation, PersonalProtocol};
use xbabel_core::{ProviderError, ProviderErrorKind};

/// Map a chatsvc Personal `NotResearched` error into a visible Hub `ProviderError`.
pub fn personal_not_researched(operation: PersonalOperation) -> ProviderError {
    match PersonalProtocol::new().ensure_researched(operation) {
        Ok(()) => ProviderError::new(format!(
            "personal Teams operation `{}` unexpectedly open",
            operation.as_str()
        )),
        Err(err) => ProviderError::with_kind(ProviderErrorKind::NotResearched, err.to_string()),
    }
}

/// Visible gate for Personal realtime until the live connection of a personal **Account** runs (upstream wave 3, ticket 17).
pub fn start_personal_realtime() -> Result<(), ProviderError> {
    Err(personal_surface_not_researched("realtime_connect"))
}

/// Visible gate for Personal surfaces that are not a chatsvc `PersonalOperation` yet
/// (Channel list, cards, GIFs, ScheduledMessage).
pub fn personal_surface_not_researched(surface: &str) -> ProviderError {
    ProviderError::with_kind(
        ProviderErrorKind::NotResearched,
        format!(
            "personal Teams operation `{surface}` is not researched yet; capture teams.live.com first"
        ),
    )
}
