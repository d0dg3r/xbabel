//! «Erneut anmelden» on the **Account** card: the fixed identity and, for a secret
//! **Account**, the labelled secret field.

use super::*;

impl XbabelHubView {
    /// `None` when this **Account** offers no reauthentication.
    pub(super) fn account_reauthentication_block(&self, account_id: &AccountId) -> Option<Div> {
        let form = self
            .hub
            .settings_account_reauthentication_form(account_id)?;
        let meta = surface::settings_meta();
        let line = || {
            div()
                .min_w_0()
                .truncate()
                .font_family(meta.family)
                .font_weight(FontWeight(f32::from(meta.weight)))
                .text_size(px(f32::from(meta.size_px)))
                .text_color(Self::settings_rgba(meta.color))
        };
        Some(
            v_flex()
                .gap_1()
                .child(line().child(form.identity))
                .when_some(form.secret_label, |column, label| {
                    let painted = format!("reauth-label {label}");
                    column
                        .child(line().child(label).debug_selector(move || painted))
                        .child(
                            div()
                                .px(px(9.))
                                .py(px(5.))
                                .rounded(px(6.))
                                .bg(Self::settings_rgba(
                                    surface::ObsidianElevation::Input.color(),
                                ))
                                .border_1()
                                .border_color(Self::settings_rgba(
                                    surface::ObsidianBorder::Default.color(),
                                ))
                                .child(
                                    Input::new(&self.reauth_secret_input)
                                        .appearance(false)
                                        .mask_toggle(),
                                ),
                        )
                }),
        )
    }
}
