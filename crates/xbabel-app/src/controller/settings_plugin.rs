//! IPC plugin connect from the Settings onboarding form.

use super::*;

impl HubController {
    /// Connects a plugin **Account** from the selected onboarding field values.
    pub fn connect_plugin_from_onboarding(
        &mut self,
        context: ContextKind,
    ) -> Result<String, String> {
        let name = self.onboarding_connect_values.name.trim().to_string();
        let command = self.onboarding_connect_values.url.trim().to_string();
        if command.is_empty() {
            return Err(self.settings_need_plugin_path().into());
        }
        let args: Vec<String> = self
            .onboarding_connect_values
            .username
            .split_whitespace()
            .map(str::to_string)
            .collect();
        self.add_plugin_account(&name, &command, &args, context, None)
            .map_err(|err| {
                self.settings_connect_failure(
                    OnboardingProviderKind::IpcPlugin,
                    &err.to_string(),
                    &[],
                )
            })
    }
}
