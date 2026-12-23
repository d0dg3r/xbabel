//! Matrix connect from the Settings onboarding form.

use super::*;

impl HubController {
    /// Connects a Matrix **Account** from the selected onboarding field values.
    pub fn connect_matrix_from_onboarding(
        &mut self,
        context: ContextKind,
    ) -> Result<String, String> {
        let name = self.onboarding_connect_values.name.trim().to_string();
        let homeserver = self.onboarding_connect_values.url.trim().to_string();
        let user_id = self.onboarding_connect_values.username.trim().to_string();
        let secret = self.onboarding_connect_values.secret.clone();
        if homeserver.is_empty() {
            return Err(self.settings_need_matrix_url().into());
        }
        if user_id.is_empty() {
            return Err(self.settings_need_matrix_mxid().into());
        }
        if secret.trim().is_empty() {
            return Err(self.settings_need_matrix_token().into());
        }
        let typed_device = self.onboarding_connect_values.device_id.trim();
        let device_id = if typed_device.is_empty() {
            "XBABEL".to_string()
        } else {
            typed_device.to_string()
        };
        self.add_matrix_account(&name, &homeserver, &user_id, &device_id, &secret, context)
            .map_err(|err| {
                self.settings_connect_failure(
                    OnboardingProviderKind::Matrix,
                    &err.to_string(),
                    &[&secret],
                )
            })
    }
}
