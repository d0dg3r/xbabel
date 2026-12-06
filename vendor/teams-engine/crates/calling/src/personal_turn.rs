//! Personal TURN grant from `edge.skype.com/trap/tokens`.
//! The page fetch carries the SkypeToken. This type keeps realm and username only.

use serde_json::Value;

/// Personal trap host. Work IC3 uses `teams.microsoft.com/trap/tokens` instead.
pub const PERSONAL_TURN_URL: &str = "https://edge.skype.com/trap/tokens";

/// Non-secret view of one Personal TURN grant. The password stays in the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonalTurnGrant {
    pub realm: String,
    pub username: String,
}

fn contains_secret_field(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(key, child)| {
            let name = key.to_ascii_lowercase();
            name == "password"
                || name == "skypetoken"
                || name == "cookie"
                || name == "access_token"
                || name == "secret"
                || contains_secret_field(child)
        }),
        Value::Array(items) => items.iter().any(contains_secret_field),
        _ => false,
    }
}

/// Read realm and username. A body that still carries a password or SkypeToken is refused.
/// Personal `edge.skype.com/trap/tokens` answers with the grant at the top level.
/// The wrapped `{ "tokens": [ ... ] }` shape is accepted too.
pub fn grant_from_page(body: &Value) -> Result<PersonalTurnGrant, String> {
    if contains_secret_field(body) {
        return Err("trap/tokens body still contains a secret field".to_owned());
    }
    let token = body
        .get("tokens")
        .and_then(Value::as_array)
        .and_then(|tokens| tokens.first())
        .unwrap_or(body);
    let realm = token
        .get("realm")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let username = token
        .get("username")
        .and_then(Value::as_str)
        .filter(|username| !username.is_empty())
        .ok_or_else(|| "trap/tokens returned no relay token".to_owned())?
        .to_owned();
    Ok(PersonalTurnGrant { realm, username })
}
