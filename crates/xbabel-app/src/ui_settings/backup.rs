use super::*;

impl XbabelHubView {
    pub(super) fn create_hub_backup_from_fields(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .hub_backup_name_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let passphrase = self
            .hub_backup_passphrase_input
            .read(cx)
            .value()
            .to_string();
        let again = self
            .hub_backup_passphrase_again_input
            .read(cx)
            .value()
            .to_string();
        match self.hub.create_hub_backup(&name, &passphrase, &again) {
            Ok(()) => {
                self.onboarding_status = None;
                self.hub_backup_passphrase_input
                    .update(cx, |input, cx| input.set_value(String::new(), window, cx));
                self.hub_backup_passphrase_again_input
                    .update(cx, |input, cx| input.set_value(String::new(), window, cx));
            }
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    pub(super) fn delete_listed_hub_backup(&mut self, name: &str, _cx: &mut Context<Self>) {
        match self.hub.delete_hub_backup(name) {
            Ok(()) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    pub(super) fn save_listed_hub_backup(&mut self, name: &str, cx: &mut Context<Self>) {
        let path = self
            .hub_backup_path_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        match self
            .hub
            .save_hub_backup_aside(name, std::path::Path::new(&path))
        {
            Ok(()) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    pub(super) fn import_listed_hub_backup(&mut self, name: &str, cx: &mut Context<Self>) {
        let passphrase = self
            .hub_backup_import_passphrase_input
            .read(cx)
            .value()
            .to_string();
        match self
            .hub
            .begin_hub_backup_import_from_list(name, &passphrase)
        {
            Ok(_) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    pub(super) fn import_hub_backup_file(&mut self, cx: &mut Context<Self>) {
        let path = self
            .hub_backup_path_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let passphrase = self
            .hub_backup_import_passphrase_input
            .read(cx)
            .value()
            .to_string();
        match self
            .hub
            .begin_hub_backup_import_from_file(std::path::Path::new(&path), &passphrase)
        {
            Ok(_) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    pub(super) fn confirm_hub_backup_replace(&mut self, _cx: &mut Context<Self>) {
        match self.hub.confirm_hub_backup_import() {
            Ok(()) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }
}
