//! **Settings** search over the connect forms: field labels, the reauth label, and the hint.

use super::*;

impl HubController {
    /// The catalog title of one **Provider**'s connect form.
    pub(super) fn settings_connect_form_title(&self, kind: OnboardingProviderKind) -> String {
        self.settings_onboarding_catalog()
            .into_iter()
            .find(|entry| entry.kind == kind)
            .map(|entry| entry.title)
            .unwrap_or_default()
    }

    /// One hit per **Provider** form whose labels or hint contain the lowercase `query`.
    /// A query that is a **Settings** area's name lists no form: «Geräte» means that area,
    /// not Matrix's device id or the «Devices & sessions» in the Talk hint.
    pub(super) fn settings_connect_search_hits(&self, query: &str) -> Vec<SettingsSearchHit> {
        let found = |text: &str| text.to_lowercase().contains(query);
        if self
            .settings_areas()
            .iter()
            .any(|area| area.name.to_lowercase() == query)
        {
            return Vec::new();
        }
        self.settings_onboarding_catalog()
            .into_iter()
            .filter_map(|form| {
                let mut labels: Vec<String> =
                    form.fields.into_iter().map(|field| field.label).collect();
                if form.show_connect_color {
                    labels.push(self.settings_connect_color_label().into());
                }
                if form.kind == OnboardingProviderKind::Slack {
                    labels.push(self.settings_slack_reauthentication_label().into());
                }
                let label = match labels.into_iter().find(|label| found(label)) {
                    Some(label) => format!("{} · {label}", form.title),
                    None if found(&form.security_hint) => form.title,
                    None => return None,
                };
                Some(SettingsSearchHit {
                    area: SettingsArea::Accounts,
                    field: Some(SettingsField::ConnectForm(form.kind)),
                    label,
                })
            })
            .collect()
    }
}
