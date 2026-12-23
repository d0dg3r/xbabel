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
    pub(crate) fn new(window: &mut Window, cx: &mut Context<XbabelHubView>) -> Self {
        let mut input = || cx.new(|cx| InputState::new(window, cx));
        let name = input();
        let url = input();
        let username = input();
        let password = input();
        let device_id = input();
        password.update(cx, |input, cx| input.toggle_masked(window, cx));
        Self {
            name,
            url,
            username,
            password,
            device_id,
        }
    }

    fn of(&self, id: OnboardingConnectFieldId) -> &Entity<InputState> {
        match id {
            OnboardingConnectFieldId::Name => &self.name,
            OnboardingConnectFieldId::Url => &self.url,
            OnboardingConnectFieldId::Username => &self.username,
            OnboardingConnectFieldId::Secret => &self.password,
            OnboardingConnectFieldId::DeviceId => &self.device_id,
        }
    }
}

const FIELD_IDS: [OnboardingConnectFieldId; 5] = [
    OnboardingConnectFieldId::Name,
    OnboardingConnectFieldId::Url,
    OnboardingConnectFieldId::Username,
    OnboardingConnectFieldId::Secret,
    OnboardingConnectFieldId::DeviceId,
];

impl XbabelHubView {
    /// Runs before each frame and each submit. When the **Hub** renewed the form (another
    /// pane, tile, **Account** or **Settings** area), the painted inputs take the **Hub**
    /// values and the reauthentication secret is emptied. A notice stays with the form it
    /// was first painted on.
    pub(crate) fn sync_settings_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let generation = self.hub.settings_form_generation();
        if let Some(notice) = &mut self.onboarding_status
            && *notice.form_generation.get_or_insert(generation) != generation
        {
            self.onboarding_status = None;
        }
        if self.painted_form_generation == Some(generation) {
            return;
        }
        self.painted_form_generation = Some(generation);
        self.reauth_secret_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        for id in FIELD_IDS {
            let value = self.hub.settings_onboarding_connect_field_value(id);
            let value = value.to_string();
            self.onboarding_inputs
                .of(id)
                .update(cx, |input, cx| input.set_value(value, window, cx));
        }
        self.refresh_connect_placeholders(window, cx);
        if !matches!(
            self.hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(_)
        ) {
            return;
        }
        let form = self.hub.settings_onboarding_form();
        if form.kind == OnboardingProviderKind::GoogleWorkspace {
            for (id, variable) in [
                (
                    OnboardingConnectFieldId::Username,
                    "XBABEL_GOOGLE_CLIENT_ID",
                ),
                (
                    OnboardingConnectFieldId::Secret,
                    "XBABEL_GOOGLE_CLIENT_SECRET",
                ),
            ] {
                let value = std::env::var(variable).unwrap_or_default();
                self.onboarding_inputs
                    .of(id)
                    .update(cx, |input, cx| input.set_value(value, window, cx));
            }
        }
        if let Some(context) = form.connect_context {
            self.onboarding_context = context;
        }
    }

    /// The catalog placeholders of the shown form, in the active **InterfaceLanguage**.
    pub(crate) fn refresh_connect_placeholders(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for field in self.hub.settings_onboarding_form().fields {
            let placeholder = field.placeholder.unwrap_or_default();
            self.onboarding_inputs.of(field.id).update(cx, |input, cx| {
                input.set_placeholder(placeholder, window, cx)
            });
        }
    }
}
