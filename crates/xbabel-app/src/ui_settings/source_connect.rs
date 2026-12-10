//! «Mail verbinden» / «Adressbuch verbinden» on an **Account** card: the Google consent the
//! Hub asks for, and the first background fetch of the new source.

use super::*;
use crate::controller::{GoogleConsentGrant, GoogleConsentRequest, SourceConnectKind};

impl XbabelHubView {
    /// One control per source kind the **Account** may connect, such as «Mail verbinden».
    pub(super) fn render_source_connect_offers(
        &self,
        account_id: &AccountId,
        filled: &Cell<bool>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let offers = self.hub.source_connect_offers(account_id);
        let status = self.hub.settings_source_connect_status(account_id);
        let status = status.map(|line| {
            self.settings_status_line(line, surface::SettingsStatus::Error)
                .into_any_element()
        });
        offers
            .into_iter()
            .enumerate()
            .map(|(idx, kind)| {
                let account_id = account_id.clone();
                self.settings_action_button(
                    ("settings-account-source-connect", idx),
                    self.hub.settings_source_connect_label(kind),
                    false,
                    filled,
                    move |this, _, cx| this.connect_account_source(&account_id, kind, cx),
                    cx,
                )
                .into_any_element()
            })
            .chain(status)
            .collect()
    }

    /// Opens Google's consent page for the permissions the Hub asked for. The finished
    /// consent, or why it failed, goes back to the Hub through `main.rs`.
    pub(crate) fn start_source_connect_consent(
        &mut self,
        account_id: &AccountId,
        kind: SourceConnectKind,
        consent: GoogleConsentRequest,
        cx: &mut Context<Self>,
    ) {
        let scopes: Vec<&str> = consent.scopes.iter().map(String::as_str).collect();
        let started =
            self.start_google_browser_consent(consent.client_id, consent.client_secret, &scopes);
        let account_id = account_id.clone();
        let sign_in = match started {
            Ok(sign_in) => sign_in,
            Err(shown) => {
                return self.finish_source_connect_consent(&account_id, kind, Err(shown), cx);
            }
        };
        self.onboarding_status = Some(onboarding_notice(self.hub.settings_browser_google(), false));
        cx.spawn(async move |this, cx| {
            let finished = cx
                .background_executor()
                .spawn(async move { sign_in.finish() })
                .await;
            let consent = finished.map(|tokens| GoogleConsentGrant {
                refresh_token: tokens.refresh_token,
                scopes: tokens.granted_scopes,
                granted_at_epoch_secs: tokens.granted_at_epoch_secs,
            });
            let _ = this.update(cx, |view, cx| {
                view.finish_source_connect_consent(&account_id, kind, consent, cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Fetches the just connected sources once on the background executor (with its own
    /// keyring) and hands the result to the Hub, without waiting for the next sync.
    pub(crate) fn start_source_fetch(&mut self, cx: &mut Context<Self>) {
        let Some(start) = self.hub.take_source_fetch(Utc::now().timestamp()) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let fetched = cx
                .background_executor()
                .spawn(async move {
                    let secrets = OsKeyringSecretStore;
                    xbabel_mail::fetch_person_mail(
                        &start.address_book_sources,
                        &start.mail_sources,
                        &secrets,
                        start.now_epoch_secs,
                        None,
                        None,
                    )
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if let Some(notice) = view.hub.apply_source_fetch(fetched) {
                    view.onboarding_status = Some(onboarding_notice(notice, false));
                }
                cx.notify();
            });
        })
        .detach();
    }
}
