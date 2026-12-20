//! How a Teams Org call-engine start error reaches the **Hub**.

use super::*;

/// The **Hub** error of a failed call-engine start. The engine text stays, so an expired
/// **Session** still matches the **Hub**'s existing sign-in request.
pub fn org_call_start_error(error: calling::Error) -> ProviderError {
    ProviderError::new(error.to_string())
}
