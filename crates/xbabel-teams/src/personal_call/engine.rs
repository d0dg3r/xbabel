//! Personal **Call**s through the engine: it sends the invitation, carries the sound and shares
//! the screen, as for a Teams Org **Account**. SkypeToken and bearers stay in the page.

use calling::signaling::SelfIdentity;
use chatsvc::messages::MessageTransport;
use chatsvc::personal::PersonalCookieTransport;
use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, Participant, ProviderError};

use crate::org_call::{CameraHandover, org_call_start_error, spawn_org_call_bridge};
use crate::personal_chat::{own_personal_mri, short_profile_name};

/// Start the engine of a Personal `Session` and attach the same bridge a Teams Org **Account** has.
pub async fn start_live_personal_call_bridge(
    session: session::Session,
    event_tx: mpsc::UnboundedSender<CallEvent>,
) -> Result<mpsc::UnboundedSender<CallCommand>, ProviderError> {
    let identity = personal_call_identity(&PersonalCookieTransport::new(&session)).await?;
    let poll_session = session.with_independent_page_queue();
    let (engine, engine_events) = calling::CallEngine::start_personal(
        session,
        poll_session,
        calling::EngineConfig::default(),
        identity,
    )
    .await
    .map_err(org_call_start_error)?;
    Ok(spawn_org_call_bridge(
        engine,
        engine_events,
        event_tx,
        CameraHandover::of_this_computer(),
    ))
}

/// Who the **Call**s of this **Account** come from. Without an own MRI there is no engine: the
/// other side would see a stranger.
pub async fn personal_call_identity<T: MessageTransport>(
    transport: &T,
) -> Result<SelfIdentity, ProviderError> {
    let mri = own_personal_mri(transport)
        .await?
        .ok_or_else(|| ProviderError::new("the personal account names no own id yet"))?;
    // A missing name does not keep the **Call** from ringing.
    let display_name = short_profile_name(transport, &mri)
        .await
        .unwrap_or_default();
    Ok(SelfIdentity {
        object_id: mri,
        display_name,
    })
}

/// The callee of a Personal **Call**. A bare id is a consumer, except the object id of a work
/// **Account**.
pub(crate) fn personal_callee(callee: &Participant) -> Participant {
    let id = callee.id.as_str();
    let mri = if id.starts_with("live:") {
        format!("8:{id}")
    } else if is_work_object_id(id) {
        crate::org_call::org_callee_mri(id)
    } else {
        chatsvc::personal::mri_for_user_id(id)
    };
    Participant {
        id: mri,
        ..callee.clone()
    }
}

/// A bare GUID, 8-4-4-4-12 hex digits.
fn is_work_object_id(id: &str) -> bool {
    let groups: Vec<&str> = id.split('-').collect();
    groups.iter().map(|group| group.len()).eq([8, 4, 4, 4, 12])
        && groups
            .iter()
            .all(|group| group.bytes().all(|byte| byte.is_ascii_hexdigit()))
}
