//! Talk connect from the Settings onboarding form.

use super::*;

impl HubController {
    /// Connects a Talk **Account** from the selected onboarding field values.
    pub fn connect_talk_from_onboarding(&mut self, context: ContextKind) -> Result<String, String> {
        let name = self.onboarding_connect_values.name.trim().to_string();
        let base_url = self.onboarding_connect_values.url.trim().to_string();
        let username = self.onboarding_connect_values.username.trim().to_string();
        let app_password = self.onboarding_connect_values.secret.clone();
        if base_url.is_empty() {
            return Err(self.settings_need_talk_url().into());
        }
        if username.is_empty() {
            return Err(self.settings_need_talk_username().into());
        }
        if app_password.trim().is_empty() {
            return Err(self.settings_need_talk_app_password().into());
        }
        self.add_talk_account(&name, &base_url, &username, &app_password, context)
            .map_err(|err| {
                self.settings_connect_failure(
                    OnboardingProviderKind::NextcloudTalk,
                    &err.to_string(),
                    &[&app_password],
                )
            })
    }
}
