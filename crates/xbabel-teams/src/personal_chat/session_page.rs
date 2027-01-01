//! The Personal page-fetch seam over the live **Session** of the **Account**.

use chatsvc::personal::PersonalCookieTransport;

use super::*;

/// Live Personal `teams.live.com` page-fetch transport backed by a live `session::Session`.
pub struct PersonalSessionPageFetchTransport {
    session: session::Session,
}

impl PersonalSessionPageFetchTransport {
    pub fn new(session: session::Session) -> Self {
        Self { session }
    }
}

impl PersonalLivePageFetchTransport for PersonalSessionPageFetchTransport {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let session = self.session.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        run_on_runtime(runtime, move || async move {
            search_personal_directory_people(
                PersonalCookieTransport::new(&session),
                &account_id,
                &query,
            )
            .await
        })
    }

    fn open_directory_person(
        &self,
        runtime: &tokio::runtime::Handle,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let (transport, person) = (PersonalCookieTransport::new(&self.session), person.clone());
        run_on_runtime(runtime, move || async move {
            open_personal_direct_chat(&transport, &person).await
        })
    }

    fn list_conversations(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        signed_in_mri: &str,
    ) -> Result<PersonalConversationListing, ProviderError> {
        let session = self.session.clone();
        let account_id = account_id.clone();
        let signed_in_mri = signed_in_mri.to_owned();
        run_on_runtime(runtime, move || async move {
            list_with_mentions(
                PersonalCookieTransport::new(&session),
                PersonalCookieTransport::new(&session),
                &account_id,
                &signed_in_mri,
            )
            .await
        })
    }

    fn latest_messages(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let session = self.session.clone();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(runtime, move || async move {
            latest_personal_messages(PersonalCookieTransport::new(&session), &conversation_id).await
        })
    }

    fn send_text(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        text: &str,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        let session = self.session.clone();
        let conversation_id = conversation_id.to_owned();
        let text = text.to_owned();
        let display_name = display_name.to_owned();
        run_on_runtime(runtime, move || async move {
            send_personal_text(
                SendOnce::new(PersonalCookieTransport::new(&session), attempt),
                &conversation_id,
                &text,
                &display_name,
            )
            .await
        })
    }

    fn upload_voice(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        bytes: &[u8],
    ) -> Result<String, ProviderError> {
        voice::upload(runtime, self.session.clone(), conversation_id, bytes)
    }

    fn post_voice(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        url: &str,
        seconds: u32,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        let transport = SendOnce::new(PersonalCookieTransport::new(&self.session), attempt);
        voice::post(
            runtime,
            move || transport,
            conversation_id,
            url,
            seconds,
            display_name,
        )
    }

    fn mark_read(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        last_arrival_ms: i64,
    ) -> Result<(), ProviderError> {
        let (session, conversation_id) = (self.session.clone(), conversation_id.to_owned());
        run_on_runtime(runtime, move || async move {
            let transport = PersonalCookieTransport::new(&session);
            mark_personal_read(transport, &conversation_id, last_arrival_ms).await
        })
    }

    fn change_message(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        message_id: &str,
        change: PersonalMessageChange,
    ) -> Result<(), ProviderError> {
        let source = self.session.clone();
        let (conversation_id, message_id) = (conversation_id.to_owned(), message_id.to_owned());
        run_on_runtime(runtime, move || async move {
            change_personal_message(
                PersonalCookieTransport::new(&source),
                &conversation_id,
                &message_id,
                change,
            )
            .await
        })
    }

    fn get_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        mris: &[String],
    ) -> Result<Vec<(String, Option<PresenceStatus>)>, ProviderError> {
        let (session, mris) = (self.session.clone(), mris.to_vec());
        run_on_runtime(runtime, move || async move {
            fetch_personal_presence(&PersonalCookieTransport::new(&session), &mris).await
        })
    }

    fn force_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        kind: chatsvc::presence::ForcedKind,
    ) -> Result<(), ProviderError> {
        let transport = PersonalCookieTransport::new(&self.session);
        run_on_runtime(runtime, move || presence::force_presence(transport, kind))
    }

    fn fetch_media_bytes(
        &self,
        runtime: &tokio::runtime::Handle,
        url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        let (session, url) = (self.session.clone(), url.to_owned());
        run_on_runtime(runtime, move || async move {
            media::fetch_media(&session, &url).await
        })
    }

    fn fetch_participant_photo(
        &self,
        runtime: &tokio::runtime::Handle,
        mri: &str,
    ) -> Result<Option<(Vec<u8>, String)>, ProviderError> {
        let (session, mri) = (self.session.clone(), mri.to_owned());
        run_on_runtime(runtime, move || async move {
            profiles::fetch_photo(&PersonalCookieTransport::new(&session), &mri).await
        })
    }
}
