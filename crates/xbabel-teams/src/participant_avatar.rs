//! **Avatar** identity shared by both Teams **Account** kinds (ADR-0032).
//!
//! An **Avatar** belongs to the **Participant**, keyed by its Teams MRI. The key carries no
//! Org or Personal route, so the Org row and the Personal row of the same MRI resolve to one
//! cached photo.

/// Canonical Teams MRI for a **Participant** id as the Teams Providers emit it, or `None`
/// for MRI kinds that never have an **Avatar** (bots and services such as `28:…`).
///
/// Both Teams Providers strip `8:orgid:` from Direct **Participant** ids, so a bare id is an
/// Org object id and maps back to `8:orgid:<id>`. `8:live:` stays as it is.
pub fn participant_mri(participant_id: &str) -> Option<String> {
    let id = participant_id.trim();
    for prefix in ["8:orgid:", "8:live:"] {
        if let Some(rest) = id.strip_prefix(prefix) {
            return (!rest.is_empty()).then(|| id.to_owned());
        }
    }
    if id.is_empty() || has_mri_kind_prefix(id) {
        return None;
    }
    Some(format!("8:orgid:{id}"))
}

/// Provider-neutral [`xbabel_store::AvatarCache`] key for a **Participant**'s **Avatar**.
pub fn participant_avatar_cache_key(mri: &str) -> String {
    format!("participant:{mri}")
}

/// `true` for ids that start with a numeric MRI kind (`28:`, `8:teamsvisitor:`, …).
fn has_mri_kind_prefix(id: &str) -> bool {
    id.split_once(':').is_some_and(|(kind, _)| {
        !kind.is_empty() && kind.bytes().all(|byte| byte.is_ascii_digit())
    })
}
