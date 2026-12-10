//! «Mail verbinden» on an **Account** card, and the first background fetch of the new source.

use super::*;

impl XbabelHubView {
    /// One control per source kind the **Account** may connect, such as «Mail verbinden».
    pub(super) fn render_source_connect_offers(
        &self,
        account_id: &AccountId,
        filled: &Cell<bool>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let offers = self.hub.source_connect_offers(account_id);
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
            .collect()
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
