//! Voice messages of a Personal **Conversation**: the recording goes through the page into the
//! media store, the message after it.

use chatsvc::messages::{MessageTransport, Messages};
use session::Session;
use tokio::runtime::Handle;
use xbabel_core::ProviderError;

use crate::org_chat::run_on_runtime;
use crate::voice_message::{FILE_NAME, post_voice_message};

pub(super) fn upload(
    runtime: &Handle,
    session: Session,
    conversation_id: &str,
    bytes: &[u8],
) -> Result<String, ProviderError> {
    let (conversation_id, bytes) = (conversation_id.to_owned(), bytes.to_vec());
    run_on_runtime(runtime, move || async move {
        chatsvc::personal::upload_voice(&session, &conversation_id, &bytes, FILE_NAME)
            .await
            .map(|recording| recording.url)
            .map_err(|err| ProviderError::new(err.to_string()))
    })
}

pub(super) fn post<T: MessageTransport + 'static>(
    runtime: &Handle,
    transport: impl FnOnce() -> T + Send + 'static,
    conversation_id: &str,
    url: &str,
    seconds: u32,
    display_name: &str,
) -> Result<String, ProviderError> {
    let (conversation_id, url) = (conversation_id.to_owned(), url.to_owned());
    let display_name = display_name.to_owned();
    run_on_runtime(runtime, move || async move {
        let messages = Messages::for_personal(transport());
        post_voice_message(messages, &conversation_id, &url, seconds, &display_name).await
    })
}
