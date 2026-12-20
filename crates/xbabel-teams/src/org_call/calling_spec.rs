//! Map a framework-free `CallTarget` into the engine `CallSpec`.

use super::*;

/// Map a framework-free `CallTarget` into `calling::CallSpec`.
///
/// Joining a meeting from a **Conversation** still has no chat message id; the
/// engine falls back to the default meeting message until the **Hub** has one.
pub fn to_calling_spec(target: &CallTarget) -> Result<calling::CallSpec, ProviderError> {
    match target {
        CallTarget::People {
            conversation_id,
            callees,
        } => Ok(calling::CallSpec::People {
            callees: callees
                .iter()
                .map(|callee| calling::Callee {
                    mri: org_callee_mri(&callee.id),
                    display_name: callee.display_name.clone(),
                })
                .collect(),
            thread_id: conversation_id.clone(),
        }),
        CallTarget::Meeting {
            url,
            conversation_id,
            tenant_id,
            organizer_id,
            meeting_data_json,
        } => {
            let parsed = calling::breakout::target_from_join_url(url);
            let meeting_data = meeting_data_json
                .as_deref()
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
                .or_else(|| {
                    parsed
                        .as_ref()
                        .and_then(|target| target.meeting_data.clone())
                });
            let thread_id = conversation_id
                .clone()
                .or_else(|| parsed.as_ref().map(|target| target.thread_id.clone()))
                .ok_or_else(|| ProviderError::new("Meeting-Link enthält keine Conversation-ID"))?;
            let tenant_id = tenant_id
                .clone()
                .or_else(|| parsed.as_ref().map(|target| target.tenant_id.clone()))
                .ok_or_else(|| ProviderError::new("Meeting-Link enthält keine Tenant-ID"))?;
            let organizer_id = organizer_id
                .clone()
                .or_else(|| parsed.as_ref().map(|target| target.organizer_id.clone()))
                .ok_or_else(|| ProviderError::new("Meeting-Link enthält keine Organizer-ID"))?;
            Ok(calling::CallSpec::Meeting(calling::MeetingTarget {
                thread_id,
                message_id: None,
                tenant_id,
                organizer_id,
                meeting_data,
            }))
        }
    }
}
