//! «Mail verbinden» / «Adressbuch verbinden» on an **Account** card: the Google consent the
//! Hub asks for, and the first background fetch of the new source.

use super::*;
use crate::controller::{
    GoogleConsentGrant, GoogleConsentRequest, SourceConnectKind, SourceConnectStep,
    read_google_grants,
};

impl XbabelHubView {
    /// «Mail verbinden» / «Adressbuch verbinden» on an **Account** card: the Google consent
    /// the Hub asks for first, else the Hub creates the source and fetches it right away.
    fn connect_account_source(
        &mut self,
        account_id: &AccountId,
        kind: SourceConnectKind,
        cx: &mut Context<Self>,
    ) {
        let step = self.hub.source_connect_step(account_id, kind);
        if let Some(SourceConnectStep::GoogleConsent(consent)) = step {
            return self.start_source_connect_consent(account_id, kind, consent, cx);
        }
        let connected = self.hub.connect_account_source(account_id, kind);
        self.land_source_connect(connected, cx);
    }

    /// The finished Google consent goes back to the Hub, which stores the grant.
    fn finish_source_connect_consent(
        &mut self,
        account_id: &AccountId,
        kind: SourceConnectKind,
        consent: Result<GoogleConsentGrant, String>,
        cx: &mut Context<Self>,
    ) {
        self.onboarding_status = None;
        let connected = self
            .hub
            .finish_source_connect_consent(account_id, kind, consent);
        self.land_source_connect(connected, cx);
    }

    fn land_source_connect(
        &mut self,
        connected: Result<Option<String>, xbabel_store::StoreError>,
        cx: &mut Context<Self>,
    ) {
        if let Err(err) = connected {
            let message = self.hub.settings_shown_message(&err.to_string());
            self.onboarding_status = Some(onboarding_notice(message, true));
        }
        self.start_source_fetch(cx);
    }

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

    /// «API einschalten» on a source row whose Google API is switched off in the user's
    /// Google Cloud project: opens the page that switches it on.
    pub(super) fn render_source_activation(
        &self,
        source_id: &str,
        id: (&'static str, usize),
        filled: &Cell<bool>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.hub.settings_source_activation_link(source_id)?;
        let source_id = source_id.to_string();
        let control = self.settings_action_button(
            id,
            self.hub.settings_source_activation_label(),
            false,
            filled,
            move |this, _, cx| {
                let _ = this
                    .hub
                    .open_settings_source_activation(&source_id, &XdgUrlOpener);
                cx.notify();
            },
            cx,
        );
        Some(control.into_any_element())
    }

    /// Opens Google's consent page for the permissions the Hub asked for. The finished
    /// consent, or why it failed, goes back to the Hub.
    fn start_source_connect_consent(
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
            Err(raw) => {
                let shown = self.hub.settings_shown_message(&raw);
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

    /// Every tick: once after the start (and after a **HubBackup** import), reads the grants
    /// of the Google **Account**s on the background executor with its own keyring, so the
    /// **Account** cards answer from the Hub without a keyring read.
    pub(crate) fn start_google_grant_read(&mut self, cx: &mut Context<Self>) {
        let Some(read) = self.hub.begin_google_grant_read() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let (read, grants) = cx
                .background_executor()
                .spawn(async move {
                    let grants = read_google_grants(&OsKeyringSecretStore, &read);
                    (read, grants)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.hub.apply_google_grant_read(read, grants);
                cx.notify();
            });
        })
        .detach();
    }

    /// Fetches the just connected sources once on the background executor (with its own
    /// keyring) and hands the result to the Hub, without waiting for the next sync.
    fn start_source_fetch(&mut self, cx: &mut Context<Self>) {
        let Some(start) = self.hub.take_source_fetch(Utc::now().timestamp()) else {
            return;
        };
        self.hub.refresh_teams_graph_tokens();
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
