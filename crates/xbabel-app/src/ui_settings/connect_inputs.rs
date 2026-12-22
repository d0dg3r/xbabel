use super::*;

/// Painted connect inputs for the Settings onboarding form.
pub(crate) struct OnboardingConnectInputs {
    pub(crate) name: Entity<InputState>,
    pub(crate) url: Entity<InputState>,
    pub(crate) username: Entity<InputState>,
    pub(crate) password: Entity<InputState>,
    pub(crate) device_id: Entity<InputState>,
}

impl OnboardingConnectInputs {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<XbabelHubView>,
        hub: &HubController,
    ) -> Self {
        let name =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.settings_name_placeholder()));
        let url =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.settings_server_url_label()));
        let username = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.settings_username_placeholder()));
        let password = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.settings_password_placeholder()));
        password.update(cx, |input, cx| input.toggle_masked(window, cx));
        let device_id = cx.new(|cx| InputState::new(window, cx).placeholder("XBABEL"));
        Self {
            name,
            url,
            username,
            password,
            device_id,
        }
    }
}
