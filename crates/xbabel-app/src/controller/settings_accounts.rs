use super::*;
use xbabel_mail::{carddav_secret_key, imap_secret_key};
use xbabel_matrix::matrix_secret_key;
use xbabel_sip::sip_secret_key;
use xbabel_slack::slack_secret_key;
use xbabel_talk::talk_secret_key;

/// One **Settings** **Account** row in the Master list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountSummary {
    pub account_id: AccountId,
    pub title: String,
    pub context: ContextKind,
    pub provider_badge_code: String,
    pub provider_badge_accent_hex: String,
    pub provider_kind_label: String,
    pub identity: String,
    pub status: SettingsAccountStatus,
    pub status_text: String,
    pub capability_tags: Vec<String>,
}

/// Selected **Account** detail card in the **Settings** studio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountDetail {
    pub account_id: AccountId,
    pub title: String,
    pub context: ContextKind,
    pub provider_badge_code: String,
    pub provider_badge_accent_hex: String,
    pub provider_kind_label: String,
    pub identity: String,
    pub status: SettingsAccountStatus,
    pub status_text: String,
    pub capability_tags: Vec<String>,
    pub security_session_line: String,
    pub error_banner: Option<String>,
    pub enabled: bool,
    pub actions: Vec<SettingsAccountAction>,
    pub calendar_sources: Vec<SettingsAccountCalendarRow>,
    pub mail_sources: Vec<SettingsAccountOwnedSourceRow>,
    pub address_book_sources: Vec<SettingsAccountOwnedSourceRow>,
}

/// One owned **CalendarSource** row on an **Account** detail card.
/// The open card does not repeat the **Account** **Hub** label under the calendar name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountCalendarRow {
    pub source_id: String,
    pub name: String,
    /// Always `None` on the open **Account** card — the card title is already the **Account**.
    pub account_label: Option<String>,
    pub color_hex: String,
    pub access_label: String,
    pub enabled: bool,
    pub default_for_work: bool,
    pub default_for_personal: bool,
    /// Switched-on, writable, of this **Context**, and not already the default.
    pub can_set_as_default: bool,
    pub can_remove: bool,
    pub removal_armed: bool,
}

/// One **CalendarSource** on a shared **Settings** list (mixed calendars or **Context** default choice).
/// The **Hub** label of its **Account** sits under the calendar name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsSharedCalendarRow {
    pub source_id: String,
    pub name: String,
    pub account_label: String,
    pub color_hex: String,
    pub access_label: String,
    pub enabled: bool,
    pub can_remove: bool,
    pub removal_armed: bool,
}

/// One owned **MailSource** or **AddressBookSource** row on an **Account** detail card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountOwnedSourceRow {
    pub source_id: String,
    pub name: String,
    pub enabled: bool,
    pub can_remove: bool,
    pub removal_armed: bool,
}

/// **Provider**-appropriate action on an **Account** detail card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAccountAction {
    OpenTeamsWindow,
    HeadlessStart,
    ProbeSession,
    Stop,
    SyncNow,
    ToggleEnable,
    SignInAgain,
    Remove,
    Disconnect,
    CancelRemoval,
}

/// Re-authentication form for an **Account** whose secret can be replaced.
/// Identity text is fixed; the commit replaces only the keyring secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountReauthenticationForm {
    pub identity: String,
}

/// Armed removal question for one **Account**. Arming records the question and deletes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountRemovalQuestion {
    pub account_id: AccountId,
    pub label: String,
    pub prompt: String,
}

/// Kind of **Settings** source row that can be removed on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSourceKind {
    Calendar,
    Mail,
    AddressBook,
}

/// Armed removal question for one source. Arming records the question and deletes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsSourceRemovalQuestion {
    pub source_id: String,
    pub kind: SettingsSourceKind,
    pub label: String,
    pub prompt: String,
}

/// Live status for a **Settings** **Account** row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAccountStatus {
    Ok,
    Warning,
    Error,
}

/// **Account**s grouped under one **Context** heading in the Master list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountGroup {
    pub context: ContextKind,
    pub accounts: Vec<SettingsAccountSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StudioProvider {
    TeamsOrg,
    TeamsPersonal,
    Google,
    AppleIcloud,
    Nextcloud,
    CustomCaldav,
    Ics,
    Slack,
    Matrix,
    Talk,
    Sip,
    Imap,
    CardDav,
    Plugin,
}

impl HubController {
    /// Unified **Settings** **Account** list grouped by **Context**, filtered by the active
    /// **Context** filter and the **Settings** search query.
    pub fn settings_account_groups(&self) -> Vec<SettingsAccountGroup> {
        self.group_settings_accounts(true)
    }

    /// Total configured **Settings** **Account** rows before **Context**/search filters.
    pub fn settings_account_count(&self) -> usize {
        self.collect_settings_account_summaries().len()
    }

    /// Select an **Account** for the **Settings** detail studio pane.
    pub fn select_settings_account(&mut self, account_id: AccountId) {
        self.selected_settings_account_id = Some(account_id.clone());
        let present = self
            .collect_settings_account_summaries()
            .iter()
            .any(|summary| summary.account_id == account_id);
        if present {
            self.settings_studio_pane = SettingsStudioPaneMode::AccountDetail(account_id);
        }
    }

    /// Clear the **Settings** detail selection.
    pub fn clear_settings_account_selection(&mut self) {
        self.selected_settings_account_id = None;
        if let Some(account_id) = self
            .collect_settings_account_summaries()
            .into_iter()
            .next()
            .map(|summary| summary.account_id)
        {
            self.select_settings_account(account_id);
        } else {
            self.open_settings_provider_catalog();
        }
    }

    /// Currently selected **Settings** **Account**, if any.
    pub fn selected_settings_account_id(&self) -> Option<&AccountId> {
        match &self.settings_studio_pane {
            SettingsStudioPaneMode::AccountDetail(account_id) => Some(account_id),
            SettingsStudioPaneMode::AddProviderCatalog(_) => {
                self.selected_settings_account_id.as_ref()
            }
        }
    }

    /// Detail card for the selected **Settings** **Account**.
    pub fn settings_account_detail(&self) -> Option<SettingsAccountDetail> {
        let account_id = match &self.settings_studio_pane {
            SettingsStudioPaneMode::AccountDetail(account_id) => account_id.clone(),
            SettingsStudioPaneMode::AddProviderCatalog(_) => return None,
        };
        let summary = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| summary.account_id == account_id)?;
        let provider = self.studio_provider_for_summary(&summary);
        let calendar_sources = self.calendar_rows_for_account(&summary.account_id);
        let mail_sources = self.mail_rows_for_account(&summary.account_id);
        let address_book_sources = self.address_book_rows_for_account(&summary.account_id);
        let error_banner = self.error_banner_for_account(&summary.account_id);
        let enabled = self.settings_account_enabled(&summary.account_id);
        let mut actions = provider.detail_actions();
        if self.account_offers_reauthentication(&summary.account_id) {
            let insert_at = actions
                .iter()
                .position(|action| *action == SettingsAccountAction::Remove)
                .unwrap_or(actions.len());
            actions.insert(insert_at, SettingsAccountAction::SignInAgain);
        }
        if self.armed_account_removal.as_ref() == Some(&summary.account_id)
            && let Some(remove_at) = actions
                .iter()
                .position(|action| *action == SettingsAccountAction::Remove)
        {
            actions.splice(
                remove_at..=remove_at,
                [
                    SettingsAccountAction::Disconnect,
                    SettingsAccountAction::CancelRemoval,
                ],
            );
        }
        Some(SettingsAccountDetail {
            account_id: summary.account_id,
            title: summary.title,
            context: summary.context,
            provider_badge_code: summary.provider_badge_code,
            provider_badge_accent_hex: summary.provider_badge_accent_hex,
            provider_kind_label: summary.provider_kind_label,
            identity: summary.identity,
            status: summary.status,
            status_text: summary.status_text,
            capability_tags: summary.capability_tags,
            security_session_line: provider.security_session_line(self).into(),
            error_banner,
            enabled,
            actions,
            calendar_sources,
            mail_sources,
            address_book_sources,
        })
    }

    /// Fixed-identity form when this **Account** can replace a keyring secret or OAuth grant.
    pub fn settings_account_reauthentication_form(
        &self,
        account_id: &AccountId,
    ) -> Option<SettingsAccountReauthenticationForm> {
        if !self.account_offers_reauthentication(account_id) {
            return None;
        }
        let identity = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)?
            .identity;
        Some(SettingsAccountReauthenticationForm { identity })
    }

    /// The armed removal question, in the active **InterfaceLanguage**.
    /// It belongs to the armed **Account**'s detail card only.
    pub fn settings_account_removal_question(&self) -> Option<SettingsAccountRemovalQuestion> {
        let account_id = self.armed_account_removal.as_ref()?;
        match &self.settings_studio_pane {
            SettingsStudioPaneMode::AccountDetail(selected) if selected == account_id => {}
            _ => return None,
        }
        self.removal_question_for(account_id)
    }

    fn removal_question_for(
        &self,
        account_id: &AccountId,
    ) -> Option<SettingsAccountRemovalQuestion> {
        let label = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)?
            .title;
        let prompt = self.settings_account_removal_prompt(&label);
        Some(SettingsAccountRemovalQuestion {
            account_id: account_id.clone(),
            label,
            prompt,
        })
    }

    /// Arm removal of this **Account**. Nothing is deleted until the question is committed.
    /// Disarms any armed source-removal question.
    pub fn arm_settings_account_removal(
        &mut self,
        account_id: &AccountId,
    ) -> Option<SettingsAccountRemovalQuestion> {
        let present = self
            .collect_settings_account_summaries()
            .iter()
            .any(|summary| &summary.account_id == account_id);
        if !present {
            return None;
        }
        self.armed_source_removal = None;
        self.armed_account_removal = Some(account_id.clone());
        self.removal_question_for(account_id)
    }

    /// Arm removal of one **CalendarSource**, **MailSource**, or **AddressBookSource**.
    /// Nothing is deleted until the question is committed. Disarms any armed
    /// **Account** question and any other source question.
    pub fn arm_settings_source_removal(
        &mut self,
        source_id: &str,
    ) -> Option<SettingsSourceRemovalQuestion> {
        let question = self.source_removal_question_for(source_id)?;
        self.armed_account_removal = None;
        self.armed_source_removal = Some(source_id.to_string());
        Some(question)
    }

    /// The armed source-removal question, when one source is armed.
    pub fn settings_source_removal_question(&self) -> Option<SettingsSourceRemovalQuestion> {
        let source_id = self.armed_source_removal.as_deref()?;
        self.source_removal_question_for(source_id)
    }

    /// Clear the armed source-removal question. The source and its backing stay.
    pub fn cancel_settings_source_removal(&mut self) {
        self.armed_source_removal = None;
    }

    /// Commit the armed source removal: drop that source. The **Account** stays
    /// unless this was the last source of a source-only **Account**.
    pub fn commit_settings_source_removal(&mut self) -> Result<(), StoreError> {
        let Some(source_id) = self.armed_source_removal.clone() else {
            return Err(StoreError::new(self.settings_source_removal_not_armed()));
        };
        let account_id = self
            .config
            .calendar_sources
            .iter()
            .find(|source| source.id == source_id)
            .map(|source| source.account_id.clone())
            .or_else(|| {
                self.config
                    .mail_sources
                    .iter()
                    .find(|source| source.id == source_id)
                    .map(|source| source.account_id.clone())
            })
            .or_else(|| {
                self.config
                    .address_book_sources
                    .iter()
                    .find(|source| source.id == source_id)
                    .map(|source| source.account_id.clone())
            });
        let Some(account_id) = account_id else {
            self.armed_source_removal = None;
            return Err(StoreError::new(self.settings_unknown_source(&source_id)));
        };
        let drops_source_only = self
            .account_label_if_last_source_only(&account_id, &source_id)
            .is_some();
        let mail_account = self
            .config
            .mail_sources
            .iter()
            .find(|source| source.id == source_id)
            .map(|source| source.account_id.clone());
        let address_book_account = self
            .config
            .address_book_sources
            .iter()
            .find(|source| source.id == source_id)
            .map(|source| source.account_id.clone());
        let calendar = self
            .config
            .calendar_sources
            .iter()
            .any(|source| source.id == source_id);
        if calendar {
            if self.config.work_default_calendar_id.as_deref() == Some(source_id.as_str()) {
                self.config.work_default_calendar_id = None;
            }
            if self.config.personal_default_calendar_id.as_deref() == Some(source_id.as_str()) {
                self.config.personal_default_calendar_id = None;
            }
            self.config
                .calendar_sources
                .retain(|source| source.id != source_id);
            let remaining_owners: Vec<(String, AccountId)> = self
                .config
                .calendar_sources
                .iter()
                .map(|source| (source.id.clone(), source.account_id.clone()))
                .collect();
            self.store
                .forget_calendar_sources(std::slice::from_ref(&source_id), &remaining_owners)?;
            self.refresh_from_store()?;
        }
        if let Some(account_id) = mail_account {
            self.config
                .mail_sources
                .retain(|source| source.id != source_id);
            self.secrets
                .delete_secret(&imap_secret_key(&account_id, &source_id))?;
            self.person_mail_index.forget_mail_source(&source_id);
        }
        if let Some(account_id) = address_book_account {
            self.config
                .address_book_sources
                .retain(|source| source.id != source_id);
            self.secrets
                .delete_secret(&carddav_secret_key(&account_id, &source_id))?;
            self.person_mail_index
                .forget_address_book_source(&source_id);
        }
        if drops_source_only {
            let mut secret_keys = self.replaceable_secret_keys(&account_id);
            secret_keys.push(xbabel_core::outlook_graph_secret_key(&account_id));
            for key in secret_keys {
                self.secrets.delete_secret(&key)?;
            }
        }
        self.armed_source_removal = None;
        self.persist_config()
    }

    fn source_removal_question_for(
        &self,
        source_id: &str,
    ) -> Option<SettingsSourceRemovalQuestion> {
        if let Some(source) = self
            .config
            .calendar_sources
            .iter()
            .find(|source| source.id == source_id)
        {
            let label = source.name.clone();
            let prompt = self.source_removal_prompt_for(&source.account_id, source_id, &label);
            return Some(SettingsSourceRemovalQuestion {
                source_id: source.id.clone(),
                kind: SettingsSourceKind::Calendar,
                prompt,
                label,
            });
        }
        if let Some(source) = self
            .config
            .mail_sources
            .iter()
            .find(|source| source.id == source_id)
        {
            let label = source.name.clone();
            let prompt = self.source_removal_prompt_for(&source.account_id, source_id, &label);
            return Some(SettingsSourceRemovalQuestion {
                source_id: source.id.clone(),
                kind: SettingsSourceKind::Mail,
                prompt,
                label,
            });
        }
        if let Some(source) = self
            .config
            .address_book_sources
            .iter()
            .find(|source| source.id == source_id)
        {
            let label = source.name.clone();
            let prompt = self.source_removal_prompt_for(&source.account_id, source_id, &label);
            return Some(SettingsSourceRemovalQuestion {
                source_id: source.id.clone(),
                kind: SettingsSourceKind::AddressBook,
                prompt,
                label,
            });
        }
        None
    }

    fn source_removal_prompt_for(
        &self,
        account_id: &AccountId,
        source_id: &str,
        source_label: &str,
    ) -> String {
        let mut prompt = self.settings_source_removal_prompt(source_label);
        if let Some(account_label) = self.account_label_if_last_source_only(account_id, source_id) {
            prompt.push_str(&self.settings_source_removal_account_leaves_clause(&account_label));
        }
        let is_default = self.config.work_default_calendar_id.as_deref() == Some(source_id)
            || self.config.personal_default_calendar_id.as_deref() == Some(source_id);
        if is_default {
            prompt.push_str(self.settings_source_removal_default_goes_clause());
        }
        prompt
    }

    /// When removing `source_id` would drop a source-only **Account**, return that
    /// **Account**'s Hub label. Configuration rows and sibling sources keep the **Account**.
    fn account_label_if_last_source_only(
        &self,
        account_id: &AccountId,
        source_id: &str,
    ) -> Option<String> {
        if !self.account_is_source_only(account_id) {
            return None;
        }
        let remaining = self
            .config
            .calendar_sources
            .iter()
            .filter(|source| &source.account_id == account_id && source.id != source_id)
            .count()
            + self
                .config
                .mail_sources
                .iter()
                .filter(|source| &source.account_id == account_id && source.id != source_id)
                .count()
            + self
                .config
                .address_book_sources
                .iter()
                .filter(|source| &source.account_id == account_id && source.id != source_id)
                .count();
        if remaining > 0 {
            return None;
        }
        self.collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
            .map(|summary| summary.title)
    }

    fn account_is_source_only(&self, account_id: &AccountId) -> bool {
        !self
            .config
            .accounts
            .iter()
            .any(|account| &account.id == account_id)
            && !self
                .config
                .sip_endpoints
                .iter()
                .any(|endpoint| &endpoint.account_id == account_id)
            && !self
                .config
                .matrix_accounts
                .iter()
                .any(|account| &account.account_id == account_id)
            && !self
                .config
                .slack_accounts
                .iter()
                .any(|account| &account.account_id == account_id)
            && !self
                .config
                .talk_accounts
                .iter()
                .any(|account| &account.account_id == account_id)
            && !self
                .config
                .plugin_accounts
                .iter()
                .any(|account| &account.account_id == account_id)
    }

    /// Clear the armed removal question. The **Account** and its backing stay.
    pub fn cancel_settings_account_removal(&mut self) {
        self.armed_account_removal = None;
    }

    /// Commit the armed removal: drop this **Account**, its backing, its secrets, and its history.
    pub fn commit_settings_account_removal(&mut self) -> Result<(), StoreError> {
        let Some(account_id) = self.armed_account_removal.clone() else {
            return Err(StoreError::new(self.settings_account_not_found("")));
        };
        let selected = matches!(
            &self.settings_studio_pane,
            SettingsStudioPaneMode::AccountDetail(id) if id == &account_id
        );
        self.stop_teams_account(&account_id);
        self.remove_account(&account_id)?;
        self.armed_account_removal = None;
        if selected {
            self.clear_settings_account_selection();
        }
        Ok(())
    }

    /// Replace the keyring secret or OAuth grant for an existing **Account** id.
    pub fn commit_settings_account_reauthentication(
        &mut self,
        account_id: &AccountId,
        secret: &str,
    ) -> Result<(), StoreError> {
        let secret = secret.trim();
        if secret.is_empty() || !self.account_offers_reauthentication(account_id) {
            return Err(StoreError::new(
                self.settings_reauthentication_unavailable(),
            ));
        }
        for key in self.credential_secret_keys(account_id) {
            let Some(existing) = self
                .secrets
                .get_secret(&key)?
                .filter(|value| !value.is_empty())
            else {
                continue;
            };
            if let Some(grant) = replaced_oauth_grant(&existing, secret) {
                self.secrets.set_secret(&key, &grant)?;
            } else {
                self.secrets.set_secret(&key, secret)?;
            }
        }
        Ok(())
    }

    fn account_offers_reauthentication(&self, account_id: &AccountId) -> bool {
        let Some(summary) = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
        else {
            return false;
        };
        let provider = self.studio_provider_for_summary(&summary);
        if matches!(
            provider,
            StudioProvider::TeamsOrg
                | StudioProvider::TeamsPersonal
                | StudioProvider::Ics
                | StudioProvider::Plugin
        ) {
            return false;
        }
        self.credential_secret_keys(account_id)
            .iter()
            .any(|key| self.secret_is_present(key))
    }

    /// The one keyring credential this **Account** can replace.
    /// A Google grant is that one secret; client id and client secret stay inside it.
    fn credential_secret_keys(&self, account_id: &AccountId) -> Vec<String> {
        let Some(summary) = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
        else {
            return Vec::new();
        };
        match self.studio_provider_for_summary(&summary) {
            StudioProvider::Google => vec![google_secret_key(account_id)],
            StudioProvider::AppleIcloud
            | StudioProvider::Nextcloud
            | StudioProvider::CustomCaldav => {
                vec![caldav_secret_key(account_id)]
            }
            StudioProvider::Sip => self
                .config
                .sip_endpoints
                .iter()
                .filter(|endpoint| &endpoint.account_id == account_id)
                .map(|endpoint| sip_secret_key(account_id, &endpoint.id))
                .collect(),
            StudioProvider::Imap => self
                .config
                .mail_sources
                .iter()
                .filter(|source| &source.account_id == account_id)
                .map(|source| imap_secret_key(account_id, &source.id))
                .collect(),
            StudioProvider::CardDav => self
                .config
                .address_book_sources
                .iter()
                .filter(|source| &source.account_id == account_id)
                .map(|source| carddav_secret_key(account_id, &source.id))
                .collect(),
            StudioProvider::Matrix => self
                .config
                .matrix_accounts
                .iter()
                .filter(|account| &account.account_id == account_id)
                .map(|account| matrix_secret_key(account_id, &account.id))
                .collect(),
            StudioProvider::Slack => self
                .config
                .slack_accounts
                .iter()
                .filter(|account| &account.account_id == account_id)
                .map(|account| slack_secret_key(account_id, &account.id))
                .collect(),
            StudioProvider::Talk => self
                .config
                .talk_accounts
                .iter()
                .filter(|account| &account.account_id == account_id)
                .map(|account| talk_secret_key(account_id, &account.id))
                .collect(),
            StudioProvider::TeamsOrg
            | StudioProvider::TeamsPersonal
            | StudioProvider::Ics
            | StudioProvider::Plugin => Vec::new(),
        }
    }

    fn secret_is_present(&self, key: &str) -> bool {
        self.secrets
            .get_secret(key)
            .ok()
            .flatten()
            .is_some_and(|value| !value.is_empty())
    }

    pub(crate) fn replaceable_secret_keys(&self, account_id: &AccountId) -> Vec<String> {
        let mut keys = vec![caldav_secret_key(account_id), google_secret_key(account_id)];
        for endpoint in self
            .config
            .sip_endpoints
            .iter()
            .filter(|endpoint| &endpoint.account_id == account_id)
        {
            keys.push(sip_secret_key(account_id, &endpoint.id));
        }
        for source in self
            .config
            .mail_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
        {
            keys.push(imap_secret_key(account_id, &source.id));
        }
        for source in self
            .config
            .address_book_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
        {
            keys.push(carddav_secret_key(account_id, &source.id));
        }
        for account in self
            .config
            .matrix_accounts
            .iter()
            .filter(|account| &account.account_id == account_id)
        {
            keys.push(matrix_secret_key(account_id, &account.id));
        }
        for account in self
            .config
            .slack_accounts
            .iter()
            .filter(|account| &account.account_id == account_id)
        {
            keys.push(slack_secret_key(account_id, &account.id));
        }
        for account in self
            .config
            .talk_accounts
            .iter()
            .filter(|account| &account.account_id == account_id)
        {
            keys.push(talk_secret_key(account_id, &account.id));
        }
        keys
    }

    /// Store the name the **Hub** shows for this **Account**.
    /// Enter and leaving the field both call this.
    pub fn commit_settings_account_label(
        &mut self,
        account_id: &AccountId,
        name: &str,
    ) -> Result<(), StoreError> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(());
        }
        if let Some(account) = self
            .config
            .accounts
            .iter_mut()
            .find(|account| &account.id == account_id)
        {
            account.display_name = name.to_string();
            return self.persist_config();
        }
        if self.rename_listed_source_only_label(account_id, name) {
            return self.persist_config();
        }
        Ok(())
    }

    /// Move this **Account** to another **Context** as soon as the detail card asks.
    pub fn set_settings_account_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
    ) -> Result<(), StoreError> {
        let mut found = false;
        if let Some(account) = self
            .config
            .accounts
            .iter_mut()
            .find(|account| &account.id == account_id)
        {
            account.context = context;
            found = true;
        }
        for source in &mut self.config.calendar_sources {
            if &source.account_id == account_id {
                let departed = source.context;
                if departed != context {
                    let clears_work = departed == ContextKind::Work
                        && self.config.work_default_calendar_id.as_deref()
                            == Some(source.id.as_str());
                    let clears_personal = departed == ContextKind::Personal
                        && self.config.personal_default_calendar_id.as_deref()
                            == Some(source.id.as_str());
                    if clears_work {
                        self.config.work_default_calendar_id = None;
                    }
                    if clears_personal {
                        self.config.personal_default_calendar_id = None;
                    }
                }
                source.context = context;
                found = true;
            }
        }
        for source in &mut self.config.mail_sources {
            if &source.account_id == account_id {
                source.context = context;
                found = true;
            }
        }
        for source in &mut self.config.address_book_sources {
            if &source.account_id == account_id {
                source.context = context;
                found = true;
            }
        }
        for endpoint in &mut self.config.sip_endpoints {
            if &endpoint.account_id == account_id {
                endpoint.context = context;
                found = true;
            }
        }
        for account in &mut self.config.matrix_accounts {
            if &account.account_id == account_id {
                account.context = context;
                found = true;
            }
        }
        for account in &mut self.config.slack_accounts {
            if &account.account_id == account_id {
                account.context = context;
                found = true;
            }
        }
        for account in &mut self.config.talk_accounts {
            if &account.account_id == account_id {
                account.context = context;
                found = true;
            }
        }
        for account in &mut self.config.plugin_accounts {
            if &account.account_id == account_id {
                account.context = context;
                found = true;
            }
        }
        if found {
            self.store
                .set_account_history_context(account_id, context)?;
            self.cached_conversations = self.store.list_conversations()?;
            self.persist_config()?;
        }
        Ok(())
    }

    /// The **Settings** list title for a source-only **Account** is the first backing
    /// record in the same order as `collect_settings_account_summaries`.
    fn rename_listed_source_only_label(&mut self, account_id: &AccountId, name: &str) -> bool {
        let name = name.to_string();
        if let Some(source) = self
            .config
            .calendar_sources
            .iter_mut()
            .find(|source| &source.account_id == account_id)
        {
            source.name = name;
            return true;
        }
        if let Some(source) = self
            .config
            .mail_sources
            .iter_mut()
            .find(|source| &source.account_id == account_id)
        {
            source.name = name;
            return true;
        }
        if let Some(source) = self
            .config
            .address_book_sources
            .iter_mut()
            .find(|source| &source.account_id == account_id)
        {
            source.name = name;
            return true;
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter_mut()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            endpoint.name = name;
            return true;
        }
        if let Some(account) = self
            .config
            .matrix_accounts
            .iter_mut()
            .find(|account| &account.account_id == account_id)
        {
            account.name = name;
            return true;
        }
        if let Some(account) = self
            .config
            .slack_accounts
            .iter_mut()
            .find(|account| &account.account_id == account_id)
        {
            account.name = name;
            return true;
        }
        if let Some(account) = self
            .config
            .talk_accounts
            .iter_mut()
            .find(|account| &account.account_id == account_id)
        {
            account.name = name;
            return true;
        }
        if let Some(account) = self
            .config
            .plugin_accounts
            .iter_mut()
            .find(|account| &account.account_id == account_id)
        {
            account.name = name;
            return true;
        }
        false
    }

    /// Whether the **Account** (or its chat/SIP/source backing) is enabled.
    pub fn settings_account_enabled(&self, account_id: &AccountId) -> bool {
        if let Some(account) = self
            .config
            .matrix_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.enabled;
        }
        if let Some(account) = self
            .config
            .slack_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.enabled;
        }
        if let Some(account) = self
            .config
            .talk_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.enabled;
        }
        if let Some(account) = self
            .config
            .plugin_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.enabled;
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            return endpoint.enabled;
        }
        let owned_enabled = self
            .config
            .calendar_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| source.enabled)
            .chain(
                self.config
                    .mail_sources
                    .iter()
                    .filter(|source| &source.account_id == account_id)
                    .map(|source| source.enabled),
            )
            .chain(
                self.config
                    .address_book_sources
                    .iter()
                    .filter(|source| &source.account_id == account_id)
                    .map(|source| source.enabled),
            )
            .collect::<Vec<_>>();
        if owned_enabled.is_empty() {
            true
        } else {
            owned_enabled.iter().any(|enabled| *enabled)
        }
    }

    /// Enable or disable the **Account** via its chat/SIP row or owned sources.
    pub fn set_settings_account_enabled(
        &mut self,
        account_id: &AccountId,
        enabled: bool,
    ) -> Result<(), StoreError> {
        if let Some(account) = self
            .config
            .matrix_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return self.set_matrix_account_enabled(&account.id.clone(), enabled);
        }
        if let Some(account) = self
            .config
            .slack_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return self.set_slack_account_enabled(&account.id.clone(), enabled);
        }
        if let Some(account) = self
            .config
            .talk_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return self.set_talk_account_enabled(&account.id.clone(), enabled);
        }
        if let Some(account) = self
            .config
            .plugin_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return self.set_plugin_account_enabled(&account.id.clone(), enabled);
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            return self.set_sip_endpoint_enabled(&endpoint.id.clone(), enabled);
        }
        let calendar_ids: Vec<String> = self
            .config
            .calendar_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| source.id.clone())
            .collect();
        for source_id in calendar_ids {
            self.toggle_calendar_source(&source_id, enabled)?;
        }
        let mail_ids: Vec<String> = self
            .config
            .mail_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| source.id.clone())
            .collect();
        for source_id in mail_ids {
            self.toggle_mail_source(&source_id, enabled)?;
        }
        let address_book_ids: Vec<String> = self
            .config
            .address_book_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| source.id.clone())
            .collect();
        for source_id in address_book_ids {
            self.toggle_address_book_source(&source_id, enabled)?;
        }
        Ok(())
    }

    fn error_banner_for_account(&self, account_id: &AccountId) -> Option<String> {
        let owns_source = |source_id: &str| {
            self.config
                .calendar_sources
                .iter()
                .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .mail_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .address_book_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
        };
        if let Some(message) = self
            .last_sync_errors
            .iter()
            .find(|error| owns_source(&error.source_id))
            .map(|error| error.message.as_str())
        {
            return Some(self.settings_shown_message(message));
        }
        if let Some(message) = self.teams_start_errors.get(account_id) {
            return Some(self.settings_shown_message(message));
        }
        let teams_needs_auth = matches!(
            self.observed_health.get(account_id),
            Some(SessionHealth::NeedsSignIn)
        ) || matches!(
            self.teams_probe_status.get(account_id),
            Some(session_lifecycle::TeamsProbeStatus::NeedsSignIn)
        );
        if teams_needs_auth {
            return Some(
                self.settings_shown_message(self.settings_account_sync_failed_cache_available()),
            );
        }
        None
    }

    fn calendar_rows_for_account(&self, account_id: &AccountId) -> Vec<SettingsAccountCalendarRow> {
        let work_default = self.config.work_default_calendar_id.as_deref();
        let personal_default = self.config.personal_default_calendar_id.as_deref();
        let armed = self.armed_source_removal.as_deref();
        self.config
            .calendar_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| {
                let default_for_work = work_default == Some(source.id.as_str());
                let default_for_personal = personal_default == Some(source.id.as_str());
                let is_context_default = match source.context {
                    ContextKind::Work => default_for_work,
                    ContextKind::Personal => default_for_personal,
                };
                SettingsAccountCalendarRow {
                    source_id: source.id.clone(),
                    name: source.name.clone(),
                    account_label: None,
                    color_hex: source.color_hex.clone(),
                    access_label: self.settings_access_label(source.writable).into(),
                    enabled: source.enabled,
                    default_for_work,
                    default_for_personal,
                    can_set_as_default: source.enabled && source.writable && !is_context_default,
                    can_remove: true,
                    removal_armed: armed == Some(source.id.as_str()),
                }
            })
            .collect()
    }

    fn mail_rows_for_account(&self, account_id: &AccountId) -> Vec<SettingsAccountOwnedSourceRow> {
        let armed = self.armed_source_removal.as_deref();
        self.config
            .mail_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| SettingsAccountOwnedSourceRow {
                source_id: source.id.clone(),
                name: source.name.clone(),
                enabled: source.enabled,
                can_remove: true,
                removal_armed: armed == Some(source.id.as_str()),
            })
            .collect()
    }

    fn address_book_rows_for_account(
        &self,
        account_id: &AccountId,
    ) -> Vec<SettingsAccountOwnedSourceRow> {
        let armed = self.armed_source_removal.as_deref();
        self.config
            .address_book_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| SettingsAccountOwnedSourceRow {
                source_id: source.id.clone(),
                name: source.name.clone(),
                enabled: source.enabled,
                can_remove: true,
                removal_armed: armed == Some(source.id.as_str()),
            })
            .collect()
    }

    fn studio_provider_for_summary(&self, summary: &SettingsAccountSummary) -> StudioProvider {
        if let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|account| account.id == summary.account_id)
        {
            return self.studio_provider_for_account(&account.id, account.provider.clone());
        }
        if let Some(source) = self
            .config
            .calendar_sources
            .iter()
            .find(|source| source.account_id == summary.account_id)
        {
            return self.studio_provider_for_calendar(source);
        }
        if self
            .config
            .mail_sources
            .iter()
            .any(|source| source.account_id == summary.account_id)
        {
            return StudioProvider::Imap;
        }
        if self
            .config
            .address_book_sources
            .iter()
            .any(|source| source.account_id == summary.account_id)
        {
            return StudioProvider::CardDav;
        }
        if self
            .config
            .sip_endpoints
            .iter()
            .any(|endpoint| endpoint.account_id == summary.account_id)
        {
            return StudioProvider::Sip;
        }
        if self
            .config
            .matrix_accounts
            .iter()
            .any(|account| account.account_id == summary.account_id)
        {
            return StudioProvider::Matrix;
        }
        if self
            .config
            .slack_accounts
            .iter()
            .any(|account| account.account_id == summary.account_id)
        {
            return StudioProvider::Slack;
        }
        if self
            .config
            .talk_accounts
            .iter()
            .any(|account| account.account_id == summary.account_id)
        {
            return StudioProvider::Talk;
        }
        StudioProvider::Plugin
    }

    fn group_settings_accounts(&self, apply_filters: bool) -> Vec<SettingsAccountGroup> {
        let summaries = self.collect_settings_account_summaries();
        let query = self.settings_search_query.to_lowercase();
        let mut groups = Vec::new();
        for context in [ContextKind::Work, ContextKind::Personal] {
            if apply_filters && !self.context_filter.matches(context) {
                continue;
            }
            let accounts: Vec<_> = summaries
                .iter()
                .filter(|summary| summary.context == context)
                .filter(|summary| {
                    !apply_filters
                        || query.is_empty()
                        || summary.title.to_lowercase().contains(&query)
                        || summary.identity.to_lowercase().contains(&query)
                        || summary.provider_kind_label.to_lowercase().contains(&query)
                        || summary.provider_badge_code.to_lowercase().contains(&query)
                        || summary
                            .capability_tags
                            .iter()
                            .any(|tag| tag.to_lowercase().contains(&query))
                })
                .cloned()
                .collect();
            if !accounts.is_empty() {
                groups.push(SettingsAccountGroup { context, accounts });
            }
        }
        groups
    }

    pub(crate) fn collect_settings_account_summaries(&self) -> Vec<SettingsAccountSummary> {
        let mut summaries = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for account in &self.config.accounts {
            seen.insert(account.id.clone());
            summaries.push(self.summary_for_configured_account(account));
        }
        for source in &self.config.calendar_sources {
            if seen.insert(source.account_id.clone()) {
                let provider = self.studio_provider_for_calendar(source);
                summaries.push(self.summary_from_parts(
                    source.account_id.clone(),
                    source.name.clone(),
                    source.context,
                    provider,
                    self.identity_for_calendar(source),
                ));
            }
        }
        for source in &self.config.mail_sources {
            if seen.insert(source.account_id.clone()) {
                summaries.push(
                    self.summary_from_parts(
                        source.account_id.clone(),
                        source.name.clone(),
                        source.context,
                        StudioProvider::Imap,
                        source
                            .username
                            .clone()
                            .unwrap_or_else(|| source.url.clone()),
                    ),
                );
            }
        }
        for source in &self.config.address_book_sources {
            if seen.insert(source.account_id.clone()) {
                summaries.push(
                    self.summary_from_parts(
                        source.account_id.clone(),
                        source.name.clone(),
                        source.context,
                        StudioProvider::CardDav,
                        source
                            .username
                            .clone()
                            .unwrap_or_else(|| source.url.clone()),
                    ),
                );
            }
        }
        for endpoint in &self.config.sip_endpoints {
            if seen.insert(endpoint.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    endpoint.account_id.clone(),
                    endpoint.name.clone(),
                    endpoint.context,
                    StudioProvider::Sip,
                    format!("{} · {}", endpoint.registrar, endpoint.username),
                ));
            }
        }
        for account in &self.config.matrix_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Matrix,
                    account.user_id.clone(),
                ));
            }
        }
        for account in &self.config.slack_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Slack,
                    format!("{} · {}", account.team_name, account.user_id),
                ));
            }
        }
        for account in &self.config.talk_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Talk,
                    account.base_url.clone(),
                ));
            }
        }
        for account in &self.config.plugin_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Plugin,
                    account.command.clone(),
                ));
            }
        }
        summaries
    }

    fn summary_for_configured_account(
        &self,
        account: &xbabel_store::AccountConfig,
    ) -> SettingsAccountSummary {
        let provider = self.studio_provider_for_account(&account.id, account.provider.clone());
        let identity = self.identity_for_account(&account.id, provider);
        self.summary_from_parts(
            account.id.clone(),
            account.display_name.clone(),
            account.context,
            provider,
            identity,
        )
    }

    fn summary_from_parts(
        &self,
        account_id: AccountId,
        title: String,
        context: ContextKind,
        provider: StudioProvider,
        identity: String,
    ) -> SettingsAccountSummary {
        let (badge, accent) = provider.badge();
        let (status, status_text) = self.live_status_for(&account_id);
        SettingsAccountSummary {
            account_id,
            title,
            context,
            provider_badge_code: badge.into(),
            provider_badge_accent_hex: accent.into(),
            provider_kind_label: provider.kind_label(self.interface_language).into(),
            identity,
            status,
            status_text,
            capability_tags: provider
                .capability_tags(self.interface_language)
                .iter()
                .copied()
                .map(str::to_string)
                .collect(),
        }
    }

    /// Group heading for the Master list in the active **InterfaceLanguage**.
    pub fn settings_account_group_heading(&self, context: ContextKind) -> String {
        match context {
            ContextKind::Work => self.calendar_context_work().into(),
            ContextKind::Personal => self.calendar_context_personal().into(),
        }
    }

    /// Label for a detail-card action in the active **InterfaceLanguage**.
    pub fn settings_account_action_label(&self, action: SettingsAccountAction) -> String {
        match action {
            SettingsAccountAction::OpenTeamsWindow => self.settings_teams_open_window().into(),
            SettingsAccountAction::HeadlessStart => self.settings_teams_without_window().into(),
            SettingsAccountAction::ProbeSession => self.settings_teams_check_session().into(),
            SettingsAccountAction::Stop => match self.interface_language {
                InterfaceLanguage::German => "Stoppen".into(),
                InterfaceLanguage::English => "Stop".into(),
            },
            SettingsAccountAction::SyncNow => match self.interface_language {
                InterfaceLanguage::German => "Jetzt synchronisieren".into(),
                InterfaceLanguage::English => "Sync now".into(),
            },
            SettingsAccountAction::ToggleEnable => match self.interface_language {
                InterfaceLanguage::German => "Aktivieren / Deaktivieren".into(),
                InterfaceLanguage::English => "Toggle enable".into(),
            },
            SettingsAccountAction::SignInAgain => match self.interface_language {
                InterfaceLanguage::German => "Erneut anmelden".into(),
                InterfaceLanguage::English => "Sign in again".into(),
            },
            SettingsAccountAction::Remove => self.settings_delete_account().into(),
            SettingsAccountAction::Disconnect => match self.interface_language {
                InterfaceLanguage::German => "Trennen".into(),
                InterfaceLanguage::English => "Disconnect".into(),
            },
            SettingsAccountAction::CancelRemoval => match self.interface_language {
                InterfaceLanguage::German => "Abbrechen".into(),
                InterfaceLanguage::English => "Cancel".into(),
            },
        }
    }

    /// Default-calendar badge for a **CalendarSource** row in the active **InterfaceLanguage**.
    pub fn settings_default_calendar_badge(&self, context: ContextKind) -> String {
        match (self.interface_language, context) {
            (InterfaceLanguage::German, ContextKind::Work) => "Standard Arbeit".into(),
            (InterfaceLanguage::German, ContextKind::Personal) => "Standard Privat".into(),
            (InterfaceLanguage::English, ContextKind::Work) => "Default Work".into(),
            (InterfaceLanguage::English, ContextKind::Personal) => "Default Personal".into(),
        }
    }

    /// Mixed calendar list rows: every **CalendarSource**, each with its **Account** **Hub** label.
    pub fn settings_mixed_calendar_rows(&self) -> Vec<SettingsSharedCalendarRow> {
        self.config
            .calendar_sources
            .iter()
            .map(|source| self.shared_calendar_row(source))
            .collect()
    }

    /// Switched-on, writable **CalendarSource**s that may become the default of this **Context**.
    /// Each row carries the **Hub** label of its **Account** under the calendar name.
    pub fn settings_eligible_default_calendars(
        &self,
        context: ContextKind,
    ) -> Vec<SettingsSharedCalendarRow> {
        self.config
            .calendar_sources
            .iter()
            .filter(|source| source.enabled && source.writable && source.context == context)
            .map(|source| self.shared_calendar_row(source))
            .collect()
    }

    fn shared_calendar_row(&self, source: &CalendarSourceConfig) -> SettingsSharedCalendarRow {
        let armed = self.armed_source_removal.as_deref();
        SettingsSharedCalendarRow {
            source_id: source.id.clone(),
            name: source.name.clone(),
            account_label: self.hub_account_label(&source.account_id),
            color_hex: source.color_hex.clone(),
            access_label: self.settings_access_label(source.writable).into(),
            enabled: source.enabled,
            can_remove: true,
            removal_armed: armed == Some(source.id.as_str()),
        }
    }

    fn hub_account_label(&self, account_id: &AccountId) -> String {
        self.collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
            .map(|summary| summary.title)
            .unwrap_or_else(|| account_id.0.clone())
    }

    /// Set-as-default action label for an **Account** calendar row.
    pub fn settings_set_as_default_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Als Standard",
            InterfaceLanguage::English => "Set as default",
        }
    }

    fn live_status_for(&self, account_id: &AccountId) -> (SettingsAccountStatus, String) {
        let owns_source = |source_id: &str| {
            self.config
                .calendar_sources
                .iter()
                .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .mail_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .address_book_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
        };
        if self
            .last_sync_errors
            .iter()
            .any(|error| owns_source(&error.source_id))
        {
            return (
                SettingsAccountStatus::Error,
                match self.interface_language {
                    InterfaceLanguage::German => "Sync-Fehler",
                    InterfaceLanguage::English => "Sync error",
                }
                .into(),
            );
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            let health = self.sip_registrar.health(&endpoint.id);
            if !endpoint.enabled || matches!(health, Some(SessionHealth::Offline) | None) {
                return (
                    SettingsAccountStatus::Warning,
                    match self.interface_language {
                        InterfaceLanguage::German => "Offline",
                        InterfaceLanguage::English => "Offline",
                    }
                    .into(),
                );
            }
            if matches!(health, Some(SessionHealth::NeedsSignIn)) {
                return (
                    SettingsAccountStatus::Warning,
                    match self.interface_language {
                        InterfaceLanguage::German => "Anmeldung nötig",
                        InterfaceLanguage::English => "Needs sign-in",
                    }
                    .into(),
                );
            }
        }
        let teams_health = self.observed_health.get(account_id).copied().or_else(|| {
            self.teams_probe_status
                .get(account_id)
                .map(|probe| match probe {
                    session_lifecycle::TeamsProbeStatus::Connected => SessionHealth::Connected,
                    session_lifecycle::TeamsProbeStatus::NeedsSignIn => SessionHealth::NeedsSignIn,
                    session_lifecycle::TeamsProbeStatus::Loading => SessionHealth::Offline,
                })
        });
        if let Some(health) = teams_health {
            match health {
                SessionHealth::NeedsSignIn => {
                    return (
                        SettingsAccountStatus::Warning,
                        match self.interface_language {
                            InterfaceLanguage::German => "Anmeldung nötig",
                            InterfaceLanguage::English => "Needs sign-in",
                        }
                        .into(),
                    );
                }
                SessionHealth::Offline => {
                    return (
                        SettingsAccountStatus::Warning,
                        match self.interface_language {
                            InterfaceLanguage::German => "Offline",
                            InterfaceLanguage::English => "Offline",
                        }
                        .into(),
                    );
                }
                SessionHealth::Connected => {}
            }
        }
        (
            SettingsAccountStatus::Ok,
            match self.interface_language {
                InterfaceLanguage::German => "Bereit",
                InterfaceLanguage::English => "Ready",
            }
            .into(),
        )
    }

    fn studio_provider_for_account(
        &self,
        account_id: &AccountId,
        provider: ProviderKind,
    ) -> StudioProvider {
        match provider {
            ProviderKind::TeamsOrg => StudioProvider::TeamsOrg,
            ProviderKind::TeamsPersonal => StudioProvider::TeamsPersonal,
            ProviderKind::Slack => StudioProvider::Slack,
            ProviderKind::Matrix => StudioProvider::Matrix,
            ProviderKind::NextcloudTalk => StudioProvider::Talk,
            ProviderKind::Sip => StudioProvider::Sip,
            ProviderKind::ExternalPlugin(kind) => match kind.as_str() {
                "google-calendar" => StudioProvider::Google,
                "ics" => StudioProvider::Ics,
                "imap" => StudioProvider::Imap,
                "carddav" => StudioProvider::CardDav,
                "caldav" => self
                    .config
                    .calendar_sources
                    .iter()
                    .find(|source| &source.account_id == account_id)
                    .map(|source| self.studio_provider_for_calendar(source))
                    .unwrap_or(StudioProvider::CustomCaldav),
                _ => StudioProvider::Plugin,
            },
            ProviderKind::Jitsi
            | ProviderKind::GoogleMeet
            | ProviderKind::Zoom
            | ProviderKind::BigBlueButton => StudioProvider::Plugin,
        }
    }

    fn studio_provider_for_calendar(&self, source: &CalendarSourceConfig) -> StudioProvider {
        match source.kind {
            CalendarSourceKind::OutlookTeams => {
                if self.config.accounts.iter().any(|account| {
                    account.id == source.account_id
                        && account.provider == ProviderKind::TeamsPersonal
                }) {
                    StudioProvider::TeamsPersonal
                } else {
                    StudioProvider::TeamsOrg
                }
            }
            CalendarSourceKind::GoogleCalendar => StudioProvider::Google,
            CalendarSourceKind::IcsFeed => StudioProvider::Ics,
            CalendarSourceKind::CalDav => {
                let url = source.url.to_lowercase();
                if url.contains("icloud.com") {
                    StudioProvider::AppleIcloud
                } else if url.contains("nextcloud") || url.contains("/remote.php/dav") {
                    StudioProvider::Nextcloud
                } else {
                    StudioProvider::CustomCaldav
                }
            }
        }
    }

    fn identity_for_account(&self, account_id: &AccountId, provider: StudioProvider) -> String {
        if let Some(source) = self
            .config
            .calendar_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            let identity = self.identity_for_calendar(source);
            if !identity.is_empty() {
                return identity;
            }
        }
        if let Some(source) = self
            .config
            .mail_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            return source
                .username
                .clone()
                .unwrap_or_else(|| source.url.clone());
        }
        if let Some(source) = self
            .config
            .address_book_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            return source
                .username
                .clone()
                .unwrap_or_else(|| source.url.clone());
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            return format!("{} · {}", endpoint.registrar, endpoint.username);
        }
        if let Some(account) = self
            .config
            .matrix_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.user_id.clone();
        }
        if let Some(account) = self
            .config
            .slack_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return format!("{} · {}", account.team_name, account.user_id);
        }
        if let Some(account) = self
            .config
            .talk_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.base_url.clone();
        }
        if let Some(account) = self
            .config
            .plugin_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.command.clone();
        }
        let _ = provider;
        account_id.0.clone()
    }

    fn identity_for_calendar(&self, source: &CalendarSourceConfig) -> String {
        match (&source.username, source.url.as_str()) {
            (Some(user), url) if !url.is_empty() && source.kind == CalendarSourceKind::CalDav => {
                format!("{user} · {url}")
            }
            (Some(user), _) => user.clone(),
            (None, url) if !url.is_empty() && source.kind == CalendarSourceKind::IcsFeed => {
                url.to_string()
            }
            _ => String::new(),
        }
    }
}

fn replaced_oauth_grant(existing: &str, refresh_token: &str) -> Option<String> {
    let mut grant: GoogleOAuthSecret = serde_json::from_str(existing).ok()?;
    if grant.client_id.is_empty() {
        return None;
    }
    grant.refresh_token = refresh_token.to_string();
    serde_json::to_string(&grant).ok()
}

impl StudioProvider {
    fn badge(self) -> (&'static str, &'static str) {
        // Single source with the onboarding catalog badge map.
        self.as_onboarding_kind().badge()
    }

    fn as_onboarding_kind(self) -> OnboardingProviderKind {
        match self {
            Self::TeamsOrg => OnboardingProviderKind::TeamsOrg,
            Self::TeamsPersonal => OnboardingProviderKind::TeamsPersonal,
            Self::Google => OnboardingProviderKind::GoogleWorkspace,
            Self::AppleIcloud => OnboardingProviderKind::AppleIcloud,
            Self::Nextcloud => OnboardingProviderKind::Nextcloud,
            Self::CustomCaldav => OnboardingProviderKind::CustomCaldav,
            Self::Ics => OnboardingProviderKind::Ics,
            Self::Slack => OnboardingProviderKind::Slack,
            Self::Matrix => OnboardingProviderKind::Matrix,
            Self::Talk => OnboardingProviderKind::NextcloudTalk,
            Self::Sip => OnboardingProviderKind::SipVoip,
            Self::Imap => OnboardingProviderKind::Imap,
            Self::CardDav => OnboardingProviderKind::CardDav,
            Self::Plugin => OnboardingProviderKind::IpcPlugin,
        }
    }

    fn kind_label(self, language: InterfaceLanguage) -> &'static str {
        match (self, language) {
            (Self::TeamsOrg, InterfaceLanguage::German) => "Microsoft Teams · Organisation",
            (Self::TeamsOrg, InterfaceLanguage::English) => "Microsoft Teams · Org",
            (Self::TeamsPersonal, InterfaceLanguage::German) => "Microsoft Teams · Privat",
            (Self::TeamsPersonal, InterfaceLanguage::English) => "Microsoft Teams · Personal",
            (Self::Google, _) => "Google Workspace · OAuth PKCE",
            (Self::AppleIcloud, _) => "Apple iCloud · CalDAV",
            (Self::Nextcloud, _) => "Nextcloud · CalDAV",
            (Self::CustomCaldav, InterfaceLanguage::German) => "Benutzerdefiniertes CalDAV",
            (Self::CustomCaldav, InterfaceLanguage::English) => "Custom CalDAV",
            (Self::Ics, _) => "ICS",
            (Self::Slack, _) => "Slack · Web API",
            (Self::Matrix, _) => "Matrix · E2EE",
            (Self::Talk, _) => "Nextcloud Talk · OCS",
            (Self::Sip, _) => "SIP / VoIP · Softphone",
            (Self::Imap, _) => "IMAP",
            (Self::CardDav, _) => "CardDAV",
            (Self::Plugin, InterfaceLanguage::German) => "IPC-Plugin",
            (Self::Plugin, InterfaceLanguage::English) => "IPC Plugin",
        }
    }

    fn capability_tags(self, language: InterfaceLanguage) -> &'static [&'static str] {
        match (self, language) {
            (Self::TeamsOrg, InterfaceLanguage::German) => &[
                "Chat",
                "Kanal",
                "Anruf",
                "Präsenz",
                "Kalenderquelle",
                "Mailquelle",
                "MeetingStage",
            ],
            (Self::TeamsOrg, InterfaceLanguage::English) => &[
                "Chat",
                "Channel",
                "Call",
                "Presence",
                "CalendarSource",
                "MailSource",
                "MeetingStage",
            ],
            (Self::TeamsPersonal, InterfaceLanguage::German) => {
                &["Chat", "MeetingStage", "Kalenderquelle"]
            }
            (Self::TeamsPersonal, InterfaceLanguage::English) => {
                &["Chat", "MeetingStage", "CalendarSource"]
            }
            (Self::Google, InterfaceLanguage::German) => &[
                "Kalenderquelle",
                "MeetingStage",
                "Adressbuchquelle",
                "Mailquelle",
            ],
            (Self::Google, InterfaceLanguage::English) => &[
                "CalendarSource",
                "MeetingStage",
                "AddressBookSource",
                "MailSource",
            ],
            (
                Self::AppleIcloud | Self::Nextcloud | Self::CustomCaldav | Self::Ics,
                InterfaceLanguage::German,
            ) => &["Kalenderquelle"],
            (
                Self::AppleIcloud | Self::Nextcloud | Self::CustomCaldav | Self::Ics,
                InterfaceLanguage::English,
            ) => &["CalendarSource"],
            (Self::Slack, InterfaceLanguage::German) => &["Chat", "Kanal"],
            (Self::Slack, InterfaceLanguage::English) => &["Chat", "Channel"],
            (Self::Matrix, _) => &["Chat"],
            (Self::Talk, _) => &["Chat", "MeetingStage"],
            (Self::Sip, InterfaceLanguage::German) => &["Anruf"],
            (Self::Sip, InterfaceLanguage::English) => &["Call"],
            (Self::Imap, InterfaceLanguage::German) => &["Mailquelle"],
            (Self::Imap, InterfaceLanguage::English) => &["MailSource"],
            (Self::CardDav, InterfaceLanguage::German) => &["Adressbuchquelle"],
            (Self::CardDav, InterfaceLanguage::English) => &["AddressBookSource"],
            (Self::Plugin, _) => &["Chat"],
        }
    }

    fn security_session_line(self, hub: &HubController) -> &'static str {
        match self {
            Self::TeamsOrg => hub.settings_teams_org_hint(),
            Self::TeamsPersonal => hub.settings_teams_personal_hint(),
            Self::Google => hub.settings_google_hint(),
            Self::AppleIcloud => hub.settings_apple_hint(),
            Self::Nextcloud => hub.settings_nextcloud_hint(),
            Self::CustomCaldav => hub.settings_custom_caldav_hint(),
            Self::Ics => hub.settings_ics_hint(),
            Self::Slack => hub.settings_slack_hint(),
            Self::Matrix => hub.settings_matrix_hint(),
            Self::Talk => hub.settings_talk_hint(),
            Self::Sip => hub.settings_sip_hint(),
            Self::Imap => hub.settings_imap_hint(),
            Self::CardDav => hub.settings_carddav_hint(),
            Self::Plugin => hub.settings_plugin_hint(),
        }
    }

    fn detail_actions(self) -> Vec<SettingsAccountAction> {
        match self {
            Self::TeamsOrg | Self::TeamsPersonal => vec![
                SettingsAccountAction::OpenTeamsWindow,
                SettingsAccountAction::HeadlessStart,
                SettingsAccountAction::ProbeSession,
                SettingsAccountAction::Stop,
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::ToggleEnable,
                SettingsAccountAction::Remove,
            ],
            _ => vec![
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::ToggleEnable,
                SettingsAccountAction::Remove,
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn empty_hub_exposes_empty_settings_account_groups() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(hub.settings_account_groups().is_empty());
    }

    #[test]
    fn settings_account_list_groups_configured_accounts_by_context() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Microsoft Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
            ],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].context, ContextKind::Work);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(groups[0].accounts[0].account_id, AccountId("work".into()));
        assert_eq!(groups[0].accounts[0].title, "Example AG");
        assert_eq!(groups[1].context, ContextKind::Personal);
        assert_eq!(groups[1].accounts.len(), 1);
        assert_eq!(
            groups[1].accounts[0].account_id,
            AccountId("personal".into())
        );
        assert_eq!(groups[1].accounts[0].title, "Microsoft Privat");
    }

    #[test]
    fn settings_account_list_includes_orphan_calendar_sources() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-ics-1".into(),
                account_id: AccountId("ics-orphan".into()),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Feiertage ZH".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].context, ContextKind::Personal);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(
            groups[0].accounts[0].account_id,
            AccountId("ics-orphan".into())
        );
        assert_eq!(groups[0].accounts[0].title, "Feiertage ZH");
    }

    #[test]
    fn settings_account_list_includes_orphan_mail_address_book_sip_and_chat() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
            MailSourceConfig, MailSourceKind, MatrixAccountConfig, SipEndpointConfig, SipTransport,
            SlackAccountConfig,
        };

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            mail_sources: vec![MailSourceConfig {
                id: "src-imap-1".into(),
                account_id: AccountId("imap-orphan".into()),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "IMAP Postfach".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "src-carddav-1".into(),
                account_id: AccountId("carddav-orphan".into()),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Personal,
                name: "CardDAV Kontakte".into(),
                enabled: true,
                url: "https://contacts.example.ch".into(),
                username: Some("joe".into()),
            }],
            sip_endpoints: vec![SipEndpointConfig {
                id: "sip-ep-1".into(),
                account_id: AccountId("sip-orphan".into()),
                context: ContextKind::Work,
                name: "Büro SIP".into(),
                enabled: true,
                registrar: "sip.example.ch".into(),
                username: "4144".into(),
                transport: SipTransport::Udp,
                stun_url: None,
            }],
            matrix_accounts: vec![MatrixAccountConfig {
                id: "src-matrix-1".into(),
                account_id: AccountId("matrix-orphan".into()),
                context: ContextKind::Work,
                name: "Chaos & Ops".into(),
                enabled: true,
                homeserver_url: "https://matrix.org".into(),
                user_id: "@joe:matrix.org".into(),
                device_id: "XBL09".into(),
            }],
            slack_accounts: vec![SlackAccountConfig {
                id: "src-slack-1".into(),
                account_id: AccountId("slack-orphan".into()),
                context: ContextKind::Work,
                name: "KMU-Hub".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let groups = hub.settings_account_groups();
        let ids: Vec<_> = groups
            .iter()
            .flat_map(|group| group.accounts.iter().map(|a| a.account_id.0.as_str()))
            .collect();
        assert!(ids.contains(&"imap-orphan"));
        assert!(ids.contains(&"carddav-orphan"));
        assert!(ids.contains(&"sip-orphan"));
        assert!(ids.contains(&"matrix-orphan"));
        assert!(ids.contains(&"slack-orphan"));
    }

    #[test]
    fn german_teams_org_row_localises_kind_label_and_capability_pills() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let row = hub
            .settings_account_groups()
            .into_iter()
            .flat_map(|group| group.accounts)
            .find(|row| row.account_id == AccountId("teams:org:1".into()))
            .expect("teams org row");
        assert_eq!(row.provider_kind_label, "Microsoft Teams · Organisation");
        assert_eq!(
            row.capability_tags,
            vec![
                "Chat".to_string(),
                "Kanal".to_string(),
                "Anruf".to_string(),
                "Präsenz".to_string(),
                "Kalenderquelle".to_string(),
                "Mailquelle".to_string(),
                "MeetingStage".to_string(),
            ]
        );
    }

    #[test]
    fn english_teams_org_row_carries_badge_kind_identity_status_and_capabilities() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-teams-1".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Example AG".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let row = hub
            .settings_account_groups()
            .into_iter()
            .flat_map(|group| group.accounts)
            .find(|row| row.account_id == AccountId("teams:org:1".into()))
            .expect("teams org row");
        assert_eq!(row.provider_badge_code, "TO");
        assert_eq!(row.provider_badge_accent_hex, "#3B49DF");
        assert_eq!(row.provider_kind_label, "Microsoft Teams · Org");
        assert_eq!(row.identity, "joe@example.com");
        assert_eq!(row.status, SettingsAccountStatus::Ok);
        assert_eq!(row.status_text, "Ready");
        assert_eq!(
            row.capability_tags,
            vec![
                "Chat".to_string(),
                "Channel".to_string(),
                "Call".to_string(),
                "Presence".to_string(),
                "CalendarSource".to_string(),
                "MailSource".to_string(),
                "MeetingStage".to_string(),
            ]
        );
    }

    #[test]
    fn settings_account_list_follows_the_active_context_filter() {
        use xbabel_core::{AccountId, ContextFilter, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].context, ContextKind::Work);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(groups[0].accounts[0].account_id, AccountId("work".into()));
    }

    #[test]
    fn settings_account_list_follows_the_settings_search_query() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Microsoft Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("privat");
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].context, ContextKind::Personal);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(
            groups[0].accounts[0].account_id,
            AccountId("personal".into())
        );
    }

    #[test]
    fn selecting_a_settings_account_exposes_its_detail_model() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.open_settings_provider_catalog();
        assert!(hub.settings_account_detail().is_none());
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.account_id, AccountId("teams:org:1".into()));
        assert_eq!(detail.title, "Example AG");
        assert_eq!(detail.context, ContextKind::Work);
        assert_eq!(detail.status, SettingsAccountStatus::Ok);
        assert_eq!(detail.status_text, "Ready");
        assert!(detail.capability_tags.contains(&"Chat".to_string()));
        assert_eq!(
            hub.selected_settings_account_id(),
            Some(&AccountId("teams:org:1".into()))
        );
    }

    #[test]
    fn settings_account_detail_includes_a_security_session_line() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.security_session_line, hub.settings_teams_org_hint());
    }

    #[test]
    fn settings_account_detail_lists_owned_calendar_sources_with_default_flags() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-main".into(),
                    account_id: AccountId("teams:org:1".into()),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: "src-ro".into(),
                    account_id: AccountId("teams:org:1".into()),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Pikett".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: false,
                    writable: false,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: "src-other".into(),
                    account_id: AccountId("other".into()),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Personal,
                    name: "Feiertage".into(),
                    color_hex: "#475569".into(),
                    enabled: true,
                    writable: false,
                    url: "https://feiertage.ch/zh.ics".into(),
                    username: None,
                },
            ],
            work_default_calendar_id: Some("src-main".into()),
            personal_default_calendar_id: Some("src-other".into()),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.calendar_sources.len(), 2);
        assert_eq!(detail.calendar_sources[0].source_id, "src-main");
        assert_eq!(detail.calendar_sources[0].name, "Kalender");
        assert_eq!(detail.calendar_sources[0].color_hex, "#60A5FA");
        assert_eq!(detail.calendar_sources[0].access_label, "Writable");
        assert!(detail.calendar_sources[0].enabled);
        assert!(detail.calendar_sources[0].default_for_work);
        assert!(!detail.calendar_sources[0].default_for_personal);
        assert_eq!(detail.calendar_sources[1].source_id, "src-ro");
        assert_eq!(detail.calendar_sources[1].access_label, "Read only");
        assert!(!detail.calendar_sources[1].enabled);
        assert!(!detail.calendar_sources[1].default_for_work);
        assert!(!detail.calendar_sources[1].default_for_personal);
    }

    #[test]
    fn teams_auth_failure_surfaces_on_account_error_banner() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind, SessionHealth};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let raw = r#"{"error":"invalid_grant","error_description":"AADSTS70000"}"#;
        hub.teams_start_errors
            .insert(AccountId("teams:org:1".into()), raw.into());
        hub.observe_session_health(&AccountId("teams:org:1".into()), SessionHealth::NeedsSignIn);
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        let banner = detail.error_banner.expect("error banner");
        assert!(!banner.contains('{'));
        assert!(!banner.contains("invalid_grant"));
        assert!(!banner.contains("AADSTS70000"));
        assert_eq!(banner, hub.settings_shown_message(raw));
    }

    #[test]
    fn settings_account_detail_error_banner_uses_shown_message_never_raw_json() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("icloud:1".into()),
                display_name: "iCloud Familie".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Personal,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-icloud".into(),
                account_id: AccountId("icloud:1".into()),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Personal,
                name: "Familie".into(),
                color_hex: "#EAB308".into(),
                enabled: true,
                writable: true,
                url: "https://caldav.icloud.com/".into(),
                username: Some("joe@icloud.example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let raw = r#"{"error":"invalid_grant","error_description":"token revoked"}"#;
        hub.last_sync_errors = vec![SourceSyncError {
            source_id: "src-icloud".into(),
            source_name: "Familie".into(),
            message: raw.into(),
        }];
        hub.select_settings_account(AccountId("icloud:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        let banner = detail.error_banner.expect("error banner");
        assert!(!banner.contains('{'));
        assert!(!banner.contains("invalid_grant"));
        assert!(!banner.contains("error_description"));
        assert_eq!(banner, hub.settings_shown_message(raw));
        assert!(
            banner.to_lowercase().contains("cache")
                || banner.to_lowercase().contains("cached")
                || banner.contains("available")
        );
    }

    #[test]
    fn settings_account_detail_exposes_provider_appropriate_actions() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams:org:1".into()),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("slack:1".into()),
                    display_name: "KMU-Hub".into(),
                    provider: ProviderKind::Slack,
                    context: ContextKind::Work,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let teams = hub.settings_account_detail().expect("teams detail");
        assert_eq!(
            teams.actions,
            vec![
                SettingsAccountAction::OpenTeamsWindow,
                SettingsAccountAction::HeadlessStart,
                SettingsAccountAction::ProbeSession,
                SettingsAccountAction::Stop,
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::ToggleEnable,
                SettingsAccountAction::Remove,
            ]
        );
        hub.select_settings_account(AccountId("slack:1".into()));
        let slack = hub.settings_account_detail().expect("slack detail");
        assert_eq!(
            slack.actions,
            vec![
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::ToggleEnable,
                SettingsAccountAction::Remove,
            ]
        );
    }

    #[test]
    fn teams_account_live_status_reflects_observed_session_health() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind, SessionHealth};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.observe_session_health(&AccountId("teams:org:1".into()), SessionHealth::NeedsSignIn);
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.status, SettingsAccountStatus::Warning);
        assert_eq!(detail.status_text, "Needs sign-in");
    }

    #[test]
    fn settings_account_detail_exposes_toggle_enable_for_chat_account() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind, SlackAccountConfig};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("slack:1".into()),
                display_name: "KMU-Hub".into(),
                provider: ProviderKind::Slack,
                context: ContextKind::Work,
            }],
            slack_accounts: vec![SlackAccountConfig {
                id: "src-slack-1".into(),
                account_id: AccountId("slack:1".into()),
                context: ContextKind::Work,
                name: "KMU-Hub".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("slack:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert!(detail.enabled);
        assert!(
            detail
                .actions
                .contains(&SettingsAccountAction::ToggleEnable)
        );
        hub.set_settings_account_enabled(&AccountId("slack:1".into()), false)
            .expect("disable");
        let detail = hub.settings_account_detail().expect("detail");
        assert!(!detail.enabled);
        assert!(!hub.config.slack_accounts[0].enabled);
    }

    #[test]
    fn settings_account_detail_lists_owned_mail_and_address_book_sources() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
            MailSourceConfig, MailSourceKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("google:1".into()),
                display_name: "Google Workspace".into(),
                provider: ProviderKind::ExternalPlugin("google-calendar".into()),
                context: ContextKind::Personal,
            }],
            mail_sources: vec![
                MailSourceConfig {
                    id: "src-mail-1".into(),
                    account_id: AccountId("google:1".into()),
                    kind: MailSourceKind::Gmail,
                    context: ContextKind::Personal,
                    name: "Gmail".into(),
                    enabled: true,
                    url: "https://gmail.googleapis.com/".into(),
                    username: Some("joe@gmail.example.com".into()),
                    imap_port: None,
                },
                MailSourceConfig {
                    id: "src-mail-other".into(),
                    account_id: AccountId("other".into()),
                    kind: MailSourceKind::Imap,
                    context: ContextKind::Work,
                    name: "Other mailbox".into(),
                    enabled: true,
                    url: "imap.example.ch".into(),
                    username: Some("other".into()),
                    imap_port: Some(993),
                },
            ],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "src-ab-1".into(),
                account_id: AccountId("google:1".into()),
                kind: AddressBookSourceKind::GooglePeople,
                context: ContextKind::Personal,
                name: "People".into(),
                enabled: false,
                url: "https://people.googleapis.com/".into(),
                username: Some("joe@gmail.example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("google:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.mail_sources.len(), 1);
        assert_eq!(detail.mail_sources[0].source_id, "src-mail-1");
        assert_eq!(detail.mail_sources[0].name, "Gmail");
        assert!(detail.mail_sources[0].enabled);
        assert_eq!(detail.address_book_sources.len(), 1);
        assert_eq!(detail.address_book_sources[0].source_id, "src-ab-1");
        assert_eq!(detail.address_book_sources[0].name, "People");
        assert!(!detail.address_book_sources[0].enabled);
    }

    #[test]
    fn committing_a_settings_account_label_shows_it_on_the_list_and_detail() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "UCC Pro")
            .expect("commit label");

        let listed = hub
            .settings_account_groups()
            .into_iter()
            .flat_map(|group| group.accounts)
            .find(|row| row.account_id == AccountId("teams:org:1".into()))
            .expect("list row");
        assert_eq!(listed.title, "UCC Pro");
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.title, "UCC Pro");
    }

    #[test]
    fn committing_a_settings_account_label_leaves_the_provider_identity() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-main".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "UCC Pro")
            .expect("commit label");

        let listed = hub
            .settings_account_groups()
            .into_iter()
            .flat_map(|group| group.accounts)
            .find(|row| row.account_id == AccountId("teams:org:1".into()))
            .expect("list row");
        assert_eq!(listed.identity, "joe@example.com");
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.identity, "joe@example.com");
    }

    #[test]
    fn committing_a_configuration_row_label_leaves_source_names() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
            CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-cal".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            }],
            mail_sources: vec![MailSourceConfig {
                id: "src-mail".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: MailSourceKind::GraphMail,
                context: ContextKind::Work,
                name: "Posteingang".into(),
                enabled: true,
                url: "https://graph.microsoft.com/v1.0/me/messages".into(),
                username: Some("joe@example.com".into()),
                imap_port: None,
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "src-ab".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: AddressBookSourceKind::GraphContacts,
                context: ContextKind::Work,
                name: "Kontakte".into(),
                enabled: true,
                url: "https://graph.microsoft.com/v1.0/me/contacts".into(),
                username: Some("joe@example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "UCC Pro")
            .expect("commit label");

        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.calendar_sources[0].name, "Kalender");
        assert_eq!(detail.mail_sources[0].name, "Posteingang");
        assert_eq!(detail.address_book_sources[0].name, "Kontakte");
    }

    #[test]
    fn committing_a_source_only_row_label_changes_the_listed_name_only() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
            CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind,
        };

        let store = SqliteHubStore::open_in_memory().expect("store");
        let account_id = AccountId("ics-orphan".into());
        let config = HubConfig {
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-listed".into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Personal,
                    name: "Feiertage ZH".into(),
                    color_hex: "#475569".into(),
                    enabled: true,
                    writable: false,
                    url: "https://feiertage.ch/zh.ics".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-sibling".into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Personal,
                    name: "Schulferien".into(),
                    color_hex: "#64748B".into(),
                    enabled: true,
                    writable: false,
                    url: "https://feiertage.ch/ferien.ics".into(),
                    username: None,
                },
            ],
            mail_sources: vec![MailSourceConfig {
                id: "src-mail".into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Personal,
                name: "Postfach".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "src-ab".into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Personal,
                name: "Kontakte".into(),
                enabled: true,
                url: "https://contacts.example.ch".into(),
                username: Some("joe".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(account_id.clone());
        hub.commit_settings_account_label(&account_id, "Kanton ZH")
            .expect("commit label");

        let listed = hub
            .settings_account_groups()
            .into_iter()
            .flat_map(|group| group.accounts)
            .find(|row| row.account_id == account_id)
            .expect("list row");
        assert_eq!(listed.title, "Kanton ZH");
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.title, "Kanton ZH");
        assert_eq!(detail.calendar_sources[0].name, "Kanton ZH");
        assert_eq!(detail.calendar_sources[1].name, "Schulferien");
        assert_eq!(detail.mail_sources[0].name, "Postfach");
        assert_eq!(detail.address_book_sources[0].name, "Kontakte");
    }

    #[test]
    fn committing_a_blank_settings_account_label_keeps_the_previous_name() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "")
            .expect("refuse empty");
        hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "  \t")
            .expect("refuse whitespace");

        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.title, "Example AG");
        let listed = hub
            .settings_account_groups()
            .into_iter()
            .flat_map(|group| group.accounts)
            .find(|row| row.account_id == AccountId("teams:org:1".into()))
            .expect("list row");
        assert_eq!(listed.title, "Example AG");
    }

    #[test]
    fn switching_an_account_context_updates_the_detail_card_immediately() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(AccountId("teams:org:1".into()));

        hub.set_settings_account_context(&AccountId("teams:org:1".into()), ContextKind::Personal)
            .expect("switch context");

        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.context, ContextKind::Personal);
        let groups = hub.settings_account_groups();
        assert!(
            groups
                .iter()
                .find(|group| group.context == ContextKind::Work)
                .is_none_or(|group| group.accounts.is_empty())
        );
        let personal = groups
            .iter()
            .find(|group| group.context == ContextKind::Personal)
            .expect("personal group");
        assert_eq!(personal.accounts.len(), 1);
        assert_eq!(
            personal.accounts[0].account_id,
            AccountId("teams:org:1".into())
        );
        assert_eq!(personal.accounts[0].context, ContextKind::Personal);
    }

    #[test]
    fn switching_account_context_moves_every_backing_row() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
            CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, MatrixAccountConfig,
            PluginAccountConfig, ProviderKind, SipEndpointConfig, SipTransport, SlackAccountConfig,
            TalkAccountConfig,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("acct:1".into());
        let other_id = AccountId("acct:other".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: account_id.clone(),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: other_id.clone(),
                    display_name: "Andere Firma".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
            ],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "cal-moved".into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: "cal-stays".into(),
                    account_id: other_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Anderer Kalender".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("other@ch.example.com".into()),
                },
            ],
            mail_sources: vec![MailSourceConfig {
                id: "mail-moved".into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::GraphMail,
                context: ContextKind::Work,
                name: "Posteingang".into(),
                enabled: true,
                url: "https://graph.microsoft.com/v1.0/me/messages".into(),
                username: Some("joe@example.com".into()),
                imap_port: None,
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "ab-moved".into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::GraphContacts,
                context: ContextKind::Work,
                name: "Kontakte".into(),
                enabled: true,
                url: "https://graph.microsoft.com/v1.0/me/contacts".into(),
                username: Some("joe@example.com".into()),
            }],
            sip_endpoints: vec![SipEndpointConfig {
                id: "sip-moved".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Büro".into(),
                enabled: true,
                registrar: "sip.example.ch".into(),
                username: "4144".into(),
                transport: SipTransport::Udp,
                stun_url: None,
            }],
            matrix_accounts: vec![MatrixAccountConfig {
                id: "matrix-moved".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Matrix".into(),
                enabled: true,
                homeserver_url: "https://matrix.example.ch".into(),
                user_id: "@joe:example.ch".into(),
                device_id: "XBL09".into(),
            }],
            slack_accounts: vec![SlackAccountConfig {
                id: "slack-moved".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Slack".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            talk_accounts: vec![TalkAccountConfig {
                id: "talk-moved".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Talk".into(),
                enabled: true,
                base_url: "https://cloud.example.ch".into(),
                username: "joe".into(),
            }],
            plugin_accounts: vec![PluginAccountConfig {
                id: "plugin-moved".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Plugin".into(),
                enabled: true,
                command: "/usr/bin/true".into(),
                args: Vec::new(),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_settings_account_context(&account_id, ContextKind::Personal)
            .expect("switch context");

        let config = hub.config();
        assert_eq!(
            config
                .calendar_sources
                .iter()
                .find(|source| source.id == "cal-moved")
                .expect("calendar")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .calendar_sources
                .iter()
                .find(|source| source.id == "cal-stays")
                .expect("other calendar")
                .context,
            ContextKind::Work
        );
        assert_eq!(
            config
                .mail_sources
                .iter()
                .find(|source| source.id == "mail-moved")
                .expect("mail")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .address_book_sources
                .iter()
                .find(|source| source.id == "ab-moved")
                .expect("address book")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .sip_endpoints
                .iter()
                .find(|endpoint| endpoint.id == "sip-moved")
                .expect("sip")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .matrix_accounts
                .iter()
                .find(|account| account.id == "matrix-moved")
                .expect("matrix")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .slack_accounts
                .iter()
                .find(|account| account.id == "slack-moved")
                .expect("slack")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .talk_accounts
                .iter()
                .find(|account| account.id == "talk-moved")
                .expect("talk")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .plugin_accounts
                .iter()
                .find(|account| account.id == "plugin-moved")
                .expect("plugin")
                .context,
            ContextKind::Personal
        );
        assert_eq!(
            config
                .accounts
                .iter()
                .find(|account| account.id == other_id)
                .expect("other account")
                .context,
            ContextKind::Work
        );
    }

    #[test]
    fn switching_account_context_moves_stored_history_without_a_sync() {
        use xbabel_core::{
            AccountId, ChannelSummary, ContextFilter, ContextKind, ConversationKind,
            ConversationSummary, DraftProposal, DraftProposalKind, ProviderKind,
        };
        use xbabel_store::{AccountConfig, DraftStore, HubStore};

        let account_id = AccountId("teams:org:1".into());
        let other_id = AccountId("teams:org:other".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: account_id.clone(),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: other_id.clone(),
                    display_name: "Andere Firma".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
            ],
            ..HubConfig::default()
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("hub.sqlite");
        {
            let mut store = SqliteHubStore::open(&path).expect("store");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-ada".into(),
                    account_id: account_id.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 1,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                })
                .expect("seed conversation");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-other".into(),
                    account_id: other_id.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Other chat".into(),
                    unread_count: 0,
                    latest_line: "Stay put".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                })
                .expect("seed other conversation");
            store
                .upsert_channel(&ChannelSummary {
                    id: "channel-ops".into(),
                    account_id: account_id.clone(),
                    title: "Ops".into(),
                    unread_count: 2,
                    latest_line: "Stand-up".into(),
                })
                .expect("seed channel");
            store
                .upsert_channel(&ChannelSummary {
                    id: "channel-other".into(),
                    account_id: other_id.clone(),
                    title: "Other room".into(),
                    unread_count: 0,
                    latest_line: "Elsewhere".into(),
                })
                .expect("seed other channel");
            store
                .create_draft(&DraftProposal {
                    id: "draft-moved".into(),
                    kind: DraftProposalKind::ChatReply,
                    context_id: ContextKind::Work,
                    account_id: account_id.clone(),
                    conversation_id: Some("chat-ada".into()),
                    body: "Antwort an Ada".into(),
                    event_id: None,
                    title: None,
                    start_epoch_secs: None,
                    end_epoch_secs: None,
                    description: None,
                    location: None,
                })
                .expect("seed draft");
            store
                .create_draft(&DraftProposal {
                    id: "draft-other".into(),
                    kind: DraftProposalKind::ChatReply,
                    context_id: ContextKind::Work,
                    account_id: other_id.clone(),
                    conversation_id: None,
                    body: "Andere Antwort".into(),
                    event_id: None,
                    title: None,
                    start_epoch_secs: None,
                    end_epoch_secs: None,
                    description: None,
                    location: None,
                })
                .expect("seed other draft");
        }
        let store = SqliteHubStore::open(&path).expect("reopen store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_settings_account_context(&account_id, ContextKind::Personal)
            .expect("switch context");

        hub.set_context_filter(ContextFilter::Personal);
        let personal_chats: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect();
        assert_eq!(personal_chats, vec!["Ada Lovelace"]);
        assert_eq!(
            hub.visible_conversations()[0].context,
            ContextKind::Personal
        );
        assert_eq!(hub.visible_conversations()[0].latest_line, "Ship the hub");
        let personal_channels: Vec<_> = hub
            .visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect();
        assert_eq!(personal_channels, vec!["Ops"]);
        let personal_drafts = hub.list_drafts_for_active_context().expect("drafts");
        assert_eq!(
            personal_drafts
                .iter()
                .map(|draft| draft.id.as_str())
                .collect::<Vec<_>>(),
            vec!["draft-moved"]
        );

        hub.set_context_filter(ContextFilter::Work);
        let work_chats: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect();
        assert_eq!(work_chats, vec!["Other chat"]);
        let work_channels: Vec<_> = hub
            .visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect();
        assert_eq!(work_channels, vec!["Other room"]);
        let work_drafts = hub.list_drafts_for_active_context().expect("drafts");
        assert_eq!(
            work_drafts
                .iter()
                .map(|draft| draft.id.as_str())
                .collect::<Vec<_>>(),
            vec!["draft-other"]
        );
    }

    #[test]
    fn switching_context_shows_backing_row_channels_under_the_new_context() {
        use xbabel_core::{
            AccountId, ChannelSummary, ContextFilter, ContextKind, MatrixAccountConfig,
            PluginAccountConfig, ProviderKind, SipEndpointConfig, SipTransport, SlackAccountConfig,
            TalkAccountConfig,
        };
        use xbabel_store::{AccountConfig, HubStore};

        let slack_id = AccountId("slack-only".into());
        let matrix_id = AccountId("matrix-only".into());
        let talk_id = AccountId("talk-only".into());
        let plugin_id = AccountId("plugin-only".into());
        let sip_id = AccountId("sip-only".into());
        let staying_id = AccountId("teams:org:stay".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: staying_id.clone(),
                display_name: "Bleibt AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            sip_endpoints: vec![SipEndpointConfig {
                id: "sip-only".into(),
                account_id: sip_id.clone(),
                context: ContextKind::Work,
                name: "SIP".into(),
                enabled: true,
                registrar: "sip.example.ch".into(),
                username: "4144".into(),
                transport: SipTransport::Udp,
                stun_url: None,
            }],
            matrix_accounts: vec![MatrixAccountConfig {
                id: "matrix-only".into(),
                account_id: matrix_id.clone(),
                context: ContextKind::Work,
                name: "Matrix".into(),
                enabled: true,
                homeserver_url: "https://matrix.example.ch".into(),
                user_id: "@joe:example.ch".into(),
                device_id: "XBL09".into(),
            }],
            slack_accounts: vec![SlackAccountConfig {
                id: "slack-only".into(),
                account_id: slack_id.clone(),
                context: ContextKind::Work,
                name: "Slack".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            talk_accounts: vec![TalkAccountConfig {
                id: "talk-only".into(),
                account_id: talk_id.clone(),
                context: ContextKind::Work,
                name: "Talk".into(),
                enabled: true,
                base_url: "https://cloud.example.ch".into(),
                username: "joe".into(),
            }],
            plugin_accounts: vec![PluginAccountConfig {
                id: "plugin-only".into(),
                account_id: plugin_id.clone(),
                context: ContextKind::Work,
                name: "Plugin".into(),
                enabled: true,
                command: "/usr/bin/true".into(),
                args: Vec::new(),
            }],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        for (id, account_id, title) in [
            ("channel-slack", slack_id.clone(), "Slack"),
            ("channel-matrix", matrix_id.clone(), "Matrix"),
            ("channel-talk", talk_id.clone(), "Talk"),
            ("channel-plugin", plugin_id.clone(), "Plugin"),
            ("channel-sip", sip_id.clone(), "SIP"),
            ("channel-stay", staying_id.clone(), "Bleibt"),
        ] {
            store
                .upsert_channel(&ChannelSummary {
                    id: id.into(),
                    account_id,
                    title: title.into(),
                    unread_count: 0,
                    latest_line: "Stand-up".into(),
                })
                .expect("seed channel");
        }
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        for account_id in [&slack_id, &matrix_id, &talk_id, &plugin_id, &sip_id] {
            hub.set_settings_account_context(account_id, ContextKind::Personal)
                .expect("switch context");
        }

        hub.set_context_filter(ContextFilter::Personal);
        let personal: Vec<_> = hub
            .visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect();
        assert_eq!(personal, vec!["Matrix", "Plugin", "SIP", "Slack", "Talk"]);

        hub.set_context_filter(ContextFilter::Work);
        let work: Vec<_> = hub
            .visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect();
        assert_eq!(work, vec!["Bleibt"]);
    }

    #[test]
    fn switching_account_context_keeps_the_running_teams_session_wanted() {
        use std::sync::{Arc, Mutex};
        use std::time::Duration;

        use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
        use xbabel_teams::TeamsAccountKind;
        use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Example AG", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let profiles = tempfile::tempdir().expect("profiles");
        hub.attach_teams_runtime(TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawn.clone()),
            Duration::ZERO,
        ));
        hub.open_hub(HubOpenMode::Interactive);

        let account_id = AccountId("teams:org:1".into());
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Headless)
        );
        let launches_before = spawn.commands().len();

        hub.set_settings_account_context(&account_id, ContextKind::Personal)
            .expect("switch context");

        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Headless)
        );
        assert_eq!(
            spawn.commands().len(),
            launches_before,
            "a Context switch does not start or stop the Session"
        );
        let spec = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.account_id == account_id)
            .expect("session still wanted");
        assert_eq!(spec.partition_name, "teams-org-1");
        assert_eq!(spec.context, ContextKind::Personal);
    }

    #[test]
    fn switching_account_context_clears_a_departed_default_calendar() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let moved = AccountId("teams:org:1".into());
        let staying = AccountId("google:1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: moved.clone(),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: staying.clone(),
                    display_name: "Google Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "cal-moved".into(),
                    account_id: moved.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Arbeit".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: "cal-stay".into(),
                    account_id: staying,
                    kind: CalendarSourceKind::GoogleCalendar,
                    context: ContextKind::Personal,
                    name: "Privat".into(),
                    color_hex: "#4285F4".into(),
                    enabled: true,
                    writable: true,
                    url: "https://www.googleapis.com/calendar/v3/calendars/primary".into(),
                    username: Some("joe@gmail.example.com".into()),
                },
            ],
            work_default_calendar_id: Some("cal-moved".into()),
            personal_default_calendar_id: Some("cal-stay".into()),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_settings_account_context(&moved, ContextKind::Personal)
            .expect("switch context");

        assert_eq!(hub.config().work_default_calendar_id, None);
        assert_eq!(
            hub.config().personal_default_calendar_id.as_deref(),
            Some("cal-stay")
        );
    }

    #[test]
    fn reauthentication_is_offered_for_a_keyring_secret_and_an_oauth_grant() {
        use xbabel_calendar::caldav::DiscoveredCalendar;
        use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let added = hub
            .add_caldav_sources(
                "iCloud",
                "joe@icloud.example.com",
                "old-app-password",
                ContextKind::Personal,
                vec![DiscoveredCalendar {
                    name: "Familie".into(),
                    url: "https://caldav.icloud.com/123/calendars/family/".into(),
                    color_hex: "#F5C542".into(),
                    writable: true,
                }],
            )
            .expect("caldav");
        let caldav_id = hub
            .config()
            .calendar_sources
            .iter()
            .find(|source| source.id == added[0])
            .expect("caldav source")
            .account_id
            .clone();
        hub.add_google_calendar_sources(
            "Google Work".into(),
            Some("joe@work.example".into()),
            ContextKind::Work,
            &GoogleOAuthSecret {
                client_id: "gcal-client-id".into(),
                client_secret: Some("google-client-secret-value".into()),
                refresh_token: "1//original-refresh".into(),
                token_endpoint: None,
            },
            "https://www.googleapis.com/calendar/v3",
            vec![GoogleCalendarInfo {
                id: "primary".into(),
                summary: "Arbeit".into(),
                primary: true,
                writable: true,
                background_color: Some("#4285F4".into()),
            }],
        )
        .expect("google");
        let google_id = hub
            .config()
            .accounts
            .iter()
            .find(|account| account.display_name == "Google Work")
            .expect("google account")
            .id
            .clone();

        hub.select_settings_account(caldav_id.clone());
        let caldav = hub.settings_account_detail().expect("caldav detail");
        assert!(caldav.actions.contains(&SettingsAccountAction::SignInAgain));
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::SignInAgain),
            "Erneut anmelden"
        );
        let form = hub
            .settings_account_reauthentication_form(&caldav_id)
            .expect("caldav form");
        assert_eq!(
            form.identity,
            "joe@icloud.example.com · https://caldav.icloud.com/123/calendars/family/"
        );

        hub.resolve_interface_language("en");
        hub.select_settings_account(google_id.clone());
        let google = hub.settings_account_detail().expect("google detail");
        assert!(google.actions.contains(&SettingsAccountAction::SignInAgain));
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::SignInAgain),
            "Sign in again"
        );
        let form = hub
            .settings_account_reauthentication_form(&google_id)
            .expect("google form");
        assert_eq!(form.identity, "joe@work.example");
    }

    #[test]
    fn committing_reauthentication_keeps_the_account_and_replaces_the_secret() {
        use xbabel_calendar::caldav::DiscoveredCalendar;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let added = hub
            .add_caldav_sources(
                "iCloud",
                "joe@icloud.example.com",
                "old-app-password",
                ContextKind::Personal,
                vec![DiscoveredCalendar {
                    name: "Familie".into(),
                    url: "https://caldav.icloud.com/123/calendars/family/".into(),
                    color_hex: "#F5C542".into(),
                    writable: true,
                }],
            )
            .expect("caldav");
        let account_id = hub
            .config()
            .calendar_sources
            .iter()
            .find(|source| source.id == added[0])
            .expect("caldav source")
            .account_id
            .clone();
        hub.select_settings_account(account_id.clone());
        hub.commit_settings_account_reauthentication(&account_id, "new-app-password")
            .expect("replace secret");

        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(hub.config().accounts[0].id, account_id);
        assert_eq!(
            hub.config().calendar_sources[0].username.as_deref(),
            Some("joe@icloud.example.com")
        );
        assert_eq!(
            hub.config().calendar_sources[0].url,
            "https://caldav.icloud.com/123/calendars/family/"
        );
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.account_id, account_id);
        assert_eq!(
            detail.identity,
            "joe@icloud.example.com · https://caldav.icloud.com/123/calendars/family/"
        );
        let stored = hub
            .secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("secret read")
            .expect("secret present");
        assert_eq!(stored, "new-app-password");
    }

    #[test]
    fn reauthentication_replaces_only_that_accounts_secret() {
        use xbabel_calendar::google::GoogleOAuthSecret;
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
            CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, MatrixAccountConfig,
            ProviderKind, SipEndpointConfig, SipTransport, SlackAccountConfig, TalkAccountConfig,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("google-1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Google Work".into(),
                provider: ProviderKind::ExternalPlugin("google-calendar".into()),
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "cal-google".into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::GoogleCalendar,
                context: ContextKind::Work,
                name: "Arbeit".into(),
                color_hex: "#4285F4".into(),
                enabled: true,
                writable: true,
                url: "https://www.googleapis.com/calendar/v3/calendars/primary".into(),
                username: Some("joe@work.example".into()),
            }],
            mail_sources: vec![MailSourceConfig {
                id: "mail-1".into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Posteingang".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe@work.example".into()),
                imap_port: Some(993),
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "ab-1".into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Kontakte".into(),
                enabled: true,
                url: "https://carddav.example.ch".into(),
                username: Some("joe@work.example".into()),
            }],
            sip_endpoints: vec![SipEndpointConfig {
                id: "sip-1".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Büro".into(),
                enabled: true,
                registrar: "sip.example.ch".into(),
                username: "4144".into(),
                transport: SipTransport::Udp,
                stun_url: None,
            }],
            matrix_accounts: vec![MatrixAccountConfig {
                id: "matrix-1".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Matrix".into(),
                enabled: true,
                homeserver_url: "https://matrix.example.ch".into(),
                user_id: "@joe:example.ch".into(),
                device_id: "XBL09".into(),
            }],
            slack_accounts: vec![SlackAccountConfig {
                id: "slack-1".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Slack".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            talk_accounts: vec![TalkAccountConfig {
                id: "talk-1".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                name: "Talk".into(),
                enabled: true,
                base_url: "https://cloud.example.ch".into(),
                username: "joe".into(),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let original = GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: Some("google-client-secret-value".into()),
            refresh_token: "1//original-refresh".into(),
            token_endpoint: None,
        };
        hub.secrets_mut()
            .set_secret(
                &google_secret_key(&account_id),
                &serde_json::to_string(&original).expect("grant json"),
            )
            .expect("google secret");
        for (key, value) in [
            (caldav_secret_key(&account_id), "caldav-password-stays"),
            (
                imap_secret_key(&account_id, "mail-1"),
                "imap-password-stays",
            ),
            (
                carddav_secret_key(&account_id, "ab-1"),
                "carddav-password-stays",
            ),
            (sip_secret_key(&account_id, "sip-1"), "sip-password-stays"),
            (
                matrix_secret_key(&account_id, "matrix-1"),
                "matrix-secret-stays",
            ),
            (
                slack_secret_key(&account_id, "slack-1"),
                "slack-secret-stays",
            ),
            (talk_secret_key(&account_id, "talk-1"), "talk-secret-stays"),
        ] {
            hub.secrets_mut()
                .set_secret(&key, value)
                .expect("other secret");
        }

        hub.commit_settings_account_reauthentication(&account_id, "1//replacement-refresh")
            .expect("replace grant");

        let stored: GoogleOAuthSecret = serde_json::from_str(
            &hub.secrets()
                .get_secret(&google_secret_key(&account_id))
                .expect("google read")
                .expect("google present"),
        )
        .expect("grant still json");
        assert_eq!(stored.client_id, "gcal-client-id");
        assert_eq!(
            stored.client_secret.as_deref(),
            Some("google-client-secret-value")
        );
        assert_eq!(stored.refresh_token, "1//replacement-refresh");
        assert_eq!(
            hub.secrets()
                .get_secret(&caldav_secret_key(&account_id))
                .expect("caldav read")
                .as_deref(),
            Some("caldav-password-stays")
        );
        assert_eq!(
            hub.secrets()
                .get_secret(&imap_secret_key(&account_id, "mail-1"))
                .expect("imap read")
                .as_deref(),
            Some("imap-password-stays")
        );
        assert_eq!(
            hub.secrets()
                .get_secret(&carddav_secret_key(&account_id, "ab-1"))
                .expect("carddav read")
                .as_deref(),
            Some("carddav-password-stays")
        );
        assert_eq!(
            hub.secrets()
                .get_secret(&sip_secret_key(&account_id, "sip-1"))
                .expect("sip read")
                .as_deref(),
            Some("sip-password-stays")
        );
        assert_eq!(
            hub.secrets()
                .get_secret(&matrix_secret_key(&account_id, "matrix-1"))
                .expect("matrix read")
                .as_deref(),
            Some("matrix-secret-stays")
        );
        assert_eq!(
            hub.secrets()
                .get_secret(&slack_secret_key(&account_id, "slack-1"))
                .expect("slack read")
                .as_deref(),
            Some("slack-secret-stays")
        );
        assert_eq!(
            hub.secrets()
                .get_secret(&talk_secret_key(&account_id, "talk-1"))
                .expect("talk read")
                .as_deref(),
            Some("talk-secret-stays")
        );
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.identity, "joe@work.example");
        assert_eq!(
            hub.config().calendar_sources[0].url,
            "https://www.googleapis.com/calendar/v3/calendars/primary"
        );
    }

    #[test]
    fn teams_plugin_and_secretless_ics_omit_reauthentication() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, PluginAccountConfig,
            ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let teams_id = AccountId("teams:org:1".into());
        let plugin_id = AccountId("plugin-1".into());
        let ics_id = AccountId("ics-1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: teams_id.clone(),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: plugin_id.clone(),
                    display_name: "Chat-Plugin".into(),
                    provider: ProviderKind::ExternalPlugin("demo".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: ics_id.clone(),
                    display_name: "Feiertage ZH".into(),
                    provider: ProviderKind::ExternalPlugin("ics".into()),
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-ics".into(),
                account_id: ics_id.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Feiertage ZH".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            }],
            plugin_accounts: vec![PluginAccountConfig {
                id: "src-plugin-1".into(),
                account_id: plugin_id.clone(),
                context: ContextKind::Work,
                name: "Chat-Plugin".into(),
                enabled: true,
                command: "/usr/bin/true".into(),
                args: Vec::new(),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&teams_id),
                "eyJhbGciOi-teams-access-token",
            )
            .expect("graph token");

        hub.select_settings_account(teams_id.clone());
        let teams = hub.settings_account_detail().expect("teams detail");
        assert!(
            teams
                .actions
                .contains(&SettingsAccountAction::OpenTeamsWindow)
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::OpenTeamsWindow),
            "Fenster öffnen"
        );
        assert!(!teams.actions.contains(&SettingsAccountAction::SignInAgain));
        assert!(
            hub.settings_account_reauthentication_form(&teams_id)
                .is_none()
        );

        hub.select_settings_account(plugin_id.clone());
        let plugin = hub.settings_account_detail().expect("plugin detail");
        assert!(!plugin.actions.contains(&SettingsAccountAction::SignInAgain));
        assert!(
            hub.settings_account_reauthentication_form(&plugin_id)
                .is_none()
        );

        hub.select_settings_account(ics_id.clone());
        let ics = hub.settings_account_detail().expect("ics detail");
        assert!(!ics.actions.contains(&SettingsAccountAction::SignInAgain));
        assert!(
            hub.settings_account_reauthentication_form(&ics_id)
                .is_none()
        );
    }

    #[test]
    fn reauthentication_keeps_teams_token_cookie_and_client_secret_off_plain_storage() {
        use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
        use xbabel_teams::TeamsAccountKind;

        struct DiagnosticsGuard;
        impl Drop for DiagnosticsGuard {
            fn drop(&mut self) {
                xbabel_core::diagnostics::clear_installed_for_test();
            }
        }

        let token = "eyJhbGciOi-teams-access-token";
        let cookie = "ESTSAUTH=teams-session-cookie";
        let client_secret = "google-client-secret-value";
        let refresh = "1//replacement-refresh-token";

        let dir = tempfile::tempdir().expect("tempdir");
        xbabel_core::diagnostics::clear_installed_for_test();
        let _guard = DiagnosticsGuard;
        xbabel_core::diagnostics::install_in(dir.path());

        let config_path = dir.path().join("config.toml");
        let sqlite_path = dir.path().join("hub.sqlite");
        let store = SqliteHubStore::open(&sqlite_path).expect("sqlite");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(config_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let teams = hub
            .add_teams_account("Example AG", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&teams.account_id),
                token,
            )
            .expect("graph token");
        let google = hub
            .add_google_calendar_sources(
                "Google Work".into(),
                Some("joe@work.example".into()),
                ContextKind::Work,
                &GoogleOAuthSecret {
                    client_id: "gcal-client-id".into(),
                    client_secret: Some(client_secret.into()),
                    refresh_token: "1//original-refresh".into(),
                    token_endpoint: None,
                },
                "https://www.googleapis.com/calendar/v3",
                vec![GoogleCalendarInfo {
                    id: "primary".into(),
                    summary: "Arbeit".into(),
                    primary: true,
                    writable: true,
                    background_color: Some("#4285F4".into()),
                }],
            )
            .expect("google");
        let google_id = google[0].account_id.clone();
        hub.commit_settings_account_reauthentication(&google_id, refresh)
            .expect("replace grant");
        let teams_commit = hub.commit_settings_account_reauthentication(&teams.account_id, cookie);
        assert!(teams_commit.is_err());

        let stored = hub
            .secrets()
            .get_secret(&google_secret_key(&google_id))
            .expect("secret read")
            .expect("grant present");
        assert!(stored.contains(client_secret), "{stored}");
        assert!(stored.contains(refresh), "{stored}");
        assert!(!stored.contains(cookie), "{stored}");
        assert!(!stored.contains(token), "{stored}");
        assert_eq!(
            hub.secrets()
                .get_secret(&xbabel_core::outlook_graph_secret_key(&teams.account_id))
                .expect("graph read")
                .as_deref(),
            Some(token)
        );

        let config_text = std::fs::read_to_string(&config_path).expect("config.toml");
        let sqlite_bytes = std::fs::read(&sqlite_path).expect("sqlite bytes");
        let sqlite_text = String::from_utf8_lossy(&sqlite_bytes);
        let log_path = dir.path().join("diagnostics.log");
        let log_text = std::fs::read_to_string(&log_path).unwrap_or_default();
        for secret in [token, cookie, client_secret, refresh] {
            assert!(!config_text.contains(secret), "{secret}");
            assert!(!sqlite_text.contains(secret), "{secret}");
            assert!(!log_text.contains(secret), "{secret}");
        }
    }

    #[test]
    fn arming_account_removal_leaves_the_account_its_secrets_sources_and_history() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ChannelSummary, ContextKind,
            ConversationKind, ConversationSummary, DraftProposal, DraftProposalKind, ProviderKind,
        };
        use xbabel_store::{AccountConfig, DraftStore, HubStore};

        let account_id = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-teams-1".into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "chat-ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 1,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("seed conversation");
        store
            .upsert_channel(&ChannelSummary {
                id: "channel-ops".into(),
                account_id: account_id.clone(),
                title: "Ops".into(),
                unread_count: 2,
                latest_line: "Stand-up".into(),
            })
            .expect("seed channel");
        store
            .create_draft(&DraftProposal {
                id: "draft-stays".into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: account_id.clone(),
                conversation_id: Some("chat-ada".into()),
                body: "Antwort an Ada".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("seed draft");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.secrets_mut()
            .set_secret(&caldav_secret_key(&account_id), "app-password-stays")
            .expect("secret");

        let question = hub
            .arm_settings_account_removal(&account_id)
            .expect("armed");
        assert_eq!(question.account_id, account_id);

        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(hub.config().accounts[0].display_name, "Example AG");
        assert_eq!(hub.config().calendar_sources.len(), 1);
        assert_eq!(hub.config().calendar_sources[0].id, "src-teams-1");
        assert_eq!(
            hub.secrets()
                .get_secret(&caldav_secret_key(&account_id))
                .expect("secret read")
                .as_deref(),
            Some("app-password-stays")
        );
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace"]
        );
        assert_eq!(
            hub.visible_channels()
                .iter()
                .map(|channel| channel.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ops"]
        );
        let drafts = hub.list_drafts_for_active_context().expect("drafts");
        assert_eq!(
            drafts
                .iter()
                .map(|draft| draft.id.as_str())
                .collect::<Vec<_>>(),
            vec!["draft-stays"]
        );
    }

    #[test]
    fn armed_account_removal_names_the_hub_label_and_what_will_go_away() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let question = hub
            .arm_settings_account_removal(&account_id)
            .expect("armed");
        assert_eq!(question.label, "Example AG");
        assert_eq!(
            question.prompt,
            "«Example AG»: Quellen, Schlüsselbund-Geheimnisse und die lokale Historie dieses Kontos gehen verloren."
        );

        hub.resolve_interface_language("en");
        let question = hub
            .settings_account_removal_question()
            .expect("still armed");
        assert_eq!(question.label, "Example AG");
        assert_eq!(
            question.prompt,
            "«Example AG»: sources, keyring secrets, and the local history of this Account will go away."
        );
    }

    #[test]
    fn armed_removal_replaces_delete_with_disconnect_and_cancel() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(account_id.clone());
        let before = hub.settings_account_detail().expect("detail");
        assert!(before.actions.contains(&SettingsAccountAction::Remove));
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::Remove),
            "Konto löschen"
        );

        hub.arm_settings_account_removal(&account_id)
            .expect("armed");
        let armed = hub.settings_account_detail().expect("armed detail");
        assert!(!armed.actions.contains(&SettingsAccountAction::Remove));
        assert!(armed.actions.contains(&SettingsAccountAction::Disconnect));
        assert!(
            armed
                .actions
                .contains(&SettingsAccountAction::CancelRemoval)
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::Disconnect),
            "Trennen"
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::CancelRemoval),
            "Abbrechen"
        );

        hub.resolve_interface_language("en");
        let english = hub.settings_account_detail().expect("english detail");
        assert!(english.actions.contains(&SettingsAccountAction::Disconnect));
        assert!(
            english
                .actions
                .contains(&SettingsAccountAction::CancelRemoval)
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::Disconnect),
            "Disconnect"
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::CancelRemoval),
            "Cancel"
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::Remove),
            "Delete account"
        );
    }

    #[test]
    fn another_accounts_card_does_not_show_the_armed_removal_question() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let armed_id = AccountId("teams:org:1".into());
        let other_id = AccountId("teams:org:2".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: armed_id.clone(),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: other_id.clone(),
                    display_name: "Andere Firma".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.select_settings_account(armed_id.clone());
        hub.arm_settings_account_removal(&armed_id).expect("armed");

        hub.select_settings_account(other_id.clone());
        assert!(hub.settings_account_removal_question().is_none());
        let other = hub.settings_account_detail().expect("other detail");
        assert_eq!(other.account_id, other_id);
        assert!(other.actions.contains(&SettingsAccountAction::Remove));
        assert!(!other.actions.contains(&SettingsAccountAction::Disconnect));
        assert!(
            !other
                .actions
                .contains(&SettingsAccountAction::CancelRemoval)
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::Remove),
            "Konto löschen"
        );

        hub.select_settings_account(armed_id.clone());
        let question = hub
            .settings_account_removal_question()
            .expect("question stays on the armed card");
        assert_eq!(question.account_id, armed_id);
        assert_eq!(question.label, "Example AG");
        let armed = hub.settings_account_detail().expect("armed detail");
        assert!(armed.actions.contains(&SettingsAccountAction::Disconnect));
        assert!(
            armed
                .actions
                .contains(&SettingsAccountAction::CancelRemoval)
        );
        assert!(!armed.actions.contains(&SettingsAccountAction::Remove));
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::Disconnect),
            "Trennen"
        );
        assert_eq!(
            hub.settings_account_action_label(SettingsAccountAction::CancelRemoval),
            "Abbrechen"
        );
    }

    #[test]
    fn cancelling_account_removal_clears_the_question_and_keeps_the_account() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ChannelSummary, ContextKind,
            ConversationKind, ConversationSummary, DraftProposal, DraftProposalKind, ProviderKind,
        };
        use xbabel_store::{AccountConfig, DraftStore, HubStore};

        let account_id = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-teams-1".into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "chat-ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 1,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("seed conversation");
        store
            .upsert_channel(&ChannelSummary {
                id: "channel-ops".into(),
                account_id: account_id.clone(),
                title: "Ops".into(),
                unread_count: 1,
                latest_line: "Stand-up".into(),
            })
            .expect("seed channel");
        store
            .create_draft(&DraftProposal {
                id: "draft-stays".into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: account_id.clone(),
                conversation_id: Some("chat-ada".into()),
                body: "Antwort an Ada".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("seed draft");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.secrets_mut()
            .set_secret(&caldav_secret_key(&account_id), "app-password-stays")
            .expect("secret");
        hub.select_settings_account(account_id.clone());
        hub.arm_settings_account_removal(&account_id)
            .expect("armed");

        hub.cancel_settings_account_removal();

        assert!(hub.settings_account_removal_question().is_none());
        let detail = hub.settings_account_detail().expect("detail");
        assert!(detail.actions.contains(&SettingsAccountAction::Remove));
        assert!(!detail.actions.contains(&SettingsAccountAction::Disconnect));
        assert_eq!(hub.config().accounts[0].display_name, "Example AG");
        assert_eq!(hub.config().calendar_sources[0].id, "src-teams-1");
        assert_eq!(
            hub.secrets()
                .get_secret(&caldav_secret_key(&account_id))
                .expect("secret read")
                .as_deref(),
            Some("app-password-stays")
        );
        assert_eq!(hub.visible_conversations()[0].title, "Ada Lovelace");
        assert_eq!(hub.visible_channels()[0].title, "Ops");
        assert_eq!(
            hub.list_drafts_for_active_context()
                .expect("drafts")
                .iter()
                .map(|draft| draft.id.as_str())
                .collect::<Vec<_>>(),
            vec!["draft-stays"]
        );
    }

    #[test]
    fn disconnecting_removes_a_configured_account_and_a_source_only_account() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
            CalendarSourceKind, ChannelSummary, ContextKind, ConversationKind, ConversationSummary,
            DraftProposal, DraftProposalKind, MailSourceConfig, MailSourceKind,
            MatrixAccountConfig, PluginAccountConfig, ProviderKind, SipEndpointConfig,
            SipTransport, SlackAccountConfig, TalkAccountConfig,
        };
        use xbabel_store::{AccountConfig, DraftStore, HubStore};

        let full_id = AccountId("acct:full".into());
        let orphan_id = AccountId("ics-orphan".into());
        let keep_id = AccountId("acct:keep".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: full_id.clone(),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: keep_id.clone(),
                    display_name: "Andere Firma".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "cal-full".into(),
                    account_id: full_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: "cal-orphan".into(),
                    account_id: orphan_id.clone(),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Personal,
                    name: "Feiertage ZH".into(),
                    color_hex: "#475569".into(),
                    enabled: true,
                    writable: false,
                    url: "https://feiertage.ch/zh.ics".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "cal-keep".into(),
                    account_id: keep_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Personal,
                    name: "Anderer Kalender".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("other@ch.example.com".into()),
                },
            ],
            mail_sources: vec![MailSourceConfig {
                id: "mail-full".into(),
                account_id: full_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Posteingang".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "ab-full".into(),
                account_id: full_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Kontakte".into(),
                enabled: true,
                url: "https://contacts.example.ch".into(),
                username: Some("joe".into()),
            }],
            sip_endpoints: vec![SipEndpointConfig {
                id: "sip-full".into(),
                account_id: full_id.clone(),
                context: ContextKind::Work,
                name: "Büro".into(),
                enabled: true,
                registrar: "sip.example.ch".into(),
                username: "4144".into(),
                transport: SipTransport::Udp,
                stun_url: None,
            }],
            matrix_accounts: vec![MatrixAccountConfig {
                id: "matrix-full".into(),
                account_id: full_id.clone(),
                context: ContextKind::Work,
                name: "Matrix".into(),
                enabled: true,
                homeserver_url: "https://matrix.example.ch".into(),
                user_id: "@joe:example.ch".into(),
                device_id: "XBL09".into(),
            }],
            slack_accounts: vec![SlackAccountConfig {
                id: "slack-full".into(),
                account_id: full_id.clone(),
                context: ContextKind::Work,
                name: "Slack".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            talk_accounts: vec![TalkAccountConfig {
                id: "talk-full".into(),
                account_id: full_id.clone(),
                context: ContextKind::Work,
                name: "Talk".into(),
                enabled: true,
                base_url: "https://cloud.example.ch".into(),
                username: "joe".into(),
            }],
            plugin_accounts: vec![PluginAccountConfig {
                id: "plugin-full".into(),
                account_id: full_id.clone(),
                context: ContextKind::Work,
                name: "Plugin".into(),
                enabled: true,
                command: "/usr/bin/true".into(),
                args: Vec::new(),
            }],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        for (id, account_id, title) in [
            ("chat-full", full_id.clone(), "Full chat"),
            ("chat-orphan", orphan_id.clone(), "Orphan chat"),
            ("chat-keep", keep_id.clone(), "Keep chat"),
        ] {
            store
                .upsert_conversation(&ConversationSummary {
                    id: id.into(),
                    account_id,
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: title.into(),
                    unread_count: 0,
                    latest_line: "line".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                })
                .expect("seed conversation");
        }
        for (id, account_id, title) in [
            ("channel-full", full_id.clone(), "Full channel"),
            ("channel-keep", keep_id.clone(), "Keep channel"),
        ] {
            store
                .upsert_channel(&ChannelSummary {
                    id: id.into(),
                    account_id,
                    title: title.into(),
                    unread_count: 0,
                    latest_line: "line".into(),
                })
                .expect("seed channel");
        }
        for (id, account_id) in [
            ("draft-full", full_id.clone()),
            ("draft-orphan", orphan_id.clone()),
            ("draft-keep", keep_id.clone()),
        ] {
            store
                .create_draft(&DraftProposal {
                    id: id.into(),
                    kind: DraftProposalKind::ChatReply,
                    context_id: ContextKind::Work,
                    account_id,
                    conversation_id: None,
                    body: "Entwurf".into(),
                    event_id: None,
                    title: None,
                    start_epoch_secs: None,
                    end_epoch_secs: None,
                    description: None,
                    location: None,
                })
                .expect("seed draft");
        }
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let secret_keys = [
            caldav_secret_key(&full_id),
            imap_secret_key(&full_id, "mail-full"),
            carddav_secret_key(&full_id, "ab-full"),
            sip_secret_key(&full_id, "sip-full"),
            matrix_secret_key(&full_id, "matrix-full"),
            slack_secret_key(&full_id, "slack-full"),
            talk_secret_key(&full_id, "talk-full"),
            caldav_secret_key(&orphan_id),
            google_secret_key(&keep_id),
        ];
        for key in &secret_keys {
            hub.secrets_mut()
                .set_secret(key, "secret-stays-until-disconnect")
                .expect("secret");
        }

        hub.arm_settings_account_removal(&full_id)
            .expect("arm full");
        hub.commit_settings_account_removal()
            .expect("disconnect full");
        assert!(hub.settings_account_removal_question().is_none());
        let config = hub.config();
        assert!(config.accounts.iter().all(|account| account.id != full_id));
        assert!(config.accounts.iter().any(|account| account.id == keep_id));
        assert!(
            config
                .calendar_sources
                .iter()
                .all(|source| source.id != "cal-full")
        );
        assert!(
            config
                .calendar_sources
                .iter()
                .any(|source| source.id == "cal-orphan")
        );
        assert!(
            config
                .calendar_sources
                .iter()
                .any(|source| source.id == "cal-keep")
        );
        assert!(config.mail_sources.is_empty());
        assert!(config.address_book_sources.is_empty());
        assert!(config.sip_endpoints.is_empty());
        assert!(config.matrix_accounts.is_empty());
        assert!(config.slack_accounts.is_empty());
        assert!(config.talk_accounts.is_empty());
        assert!(config.plugin_accounts.is_empty());
        for key in &secret_keys[..7] {
            assert_eq!(
                hub.secrets().get_secret(key).expect("secret read"),
                None,
                "{key}"
            );
        }
        assert!(
            hub.secrets()
                .get_secret(&secret_keys[7])
                .expect("orphan secret")
                .is_some()
        );
        assert!(
            hub.secrets()
                .get_secret(&secret_keys[8])
                .expect("keep secret")
                .is_some()
        );
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Keep chat", "Orphan chat"]
        );
        assert_eq!(
            hub.visible_channels()
                .iter()
                .map(|channel| channel.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Keep channel"]
        );
        assert_eq!(
            hub.list_drafts_for_active_context()
                .expect("drafts")
                .iter()
                .map(|draft| draft.id.as_str())
                .collect::<Vec<_>>(),
            vec!["draft-keep", "draft-orphan"]
        );

        hub.arm_settings_account_removal(&orphan_id)
            .expect("arm orphan");
        hub.commit_settings_account_removal()
            .expect("disconnect orphan");
        let config = hub.config();
        assert!(
            config
                .accounts
                .iter()
                .all(|account| account.id != orphan_id)
        );
        assert_eq!(config.accounts.len(), 1);
        assert_eq!(config.accounts[0].id, keep_id);
        assert_eq!(config.calendar_sources.len(), 1);
        assert_eq!(config.calendar_sources[0].id, "cal-keep");
        assert_eq!(
            hub.secrets()
                .get_secret(&secret_keys[7])
                .expect("orphan secret"),
            None
        );
        assert!(
            hub.secrets()
                .get_secret(&secret_keys[8])
                .expect("keep secret")
                .is_some()
        );
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Keep chat"]
        );
        assert_eq!(
            hub.list_drafts_for_active_context()
                .expect("drafts")
                .iter()
                .map(|draft| draft.id.as_str())
                .collect::<Vec<_>>(),
            vec!["draft-keep"]
        );
    }

    #[test]
    fn disconnecting_stops_the_teams_session_and_clears_its_default_calendar() {
        use std::sync::{Arc, Mutex};
        use std::time::Duration;

        use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
        use xbabel_teams::TeamsAccountKind;
        use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let removed = hub
            .add_teams_account("Example AG", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let kept = hub
            .add_teams_account(
                "Microsoft Privat",
                TeamsAccountKind::Personal,
                ContextKind::Personal,
            )
            .expect("personal");
        let kept_source = hub
            .config()
            .calendar_sources
            .iter()
            .find(|source| source.account_id == kept.account_id)
            .map(|source| source.id.clone())
            .expect("personal calendar");
        hub.set_context_default_calendar(ContextKind::Work, Some("src-teams-1".into()))
            .expect("work default");
        hub.set_context_default_calendar(ContextKind::Personal, Some(kept_source.clone()))
            .expect("personal default");
        let profiles = tempfile::tempdir().expect("profiles");
        hub.attach_teams_runtime(TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawn),
            Duration::ZERO,
        ));
        hub.open_hub(HubOpenMode::Interactive);
        assert_eq!(
            hub.teams_runtime().launch_mode(&removed.account_id),
            Some(TeamsLaunchMode::Headless)
        );
        assert_eq!(
            hub.teams_runtime().launch_mode(&kept.account_id),
            Some(TeamsLaunchMode::Headless)
        );

        hub.arm_settings_account_removal(&removed.account_id)
            .expect("arm");
        hub.commit_settings_account_removal().expect("disconnect");

        assert_eq!(hub.teams_runtime().launch_mode(&removed.account_id), None);
        assert!(
            hub.teams_session_specs()
                .iter()
                .all(|spec| spec.account_id != removed.account_id)
        );
        assert_eq!(
            hub.teams_runtime().launch_mode(&kept.account_id),
            Some(TeamsLaunchMode::Headless)
        );
        assert_eq!(hub.config().work_default_calendar_id, None);
        assert_eq!(
            hub.config().personal_default_calendar_id.as_deref(),
            Some(kept_source.as_str())
        );
    }

    #[test]
    fn disconnecting_keeps_teams_token_cookie_and_client_secret_off_plain_storage() {
        use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
        use xbabel_teams::TeamsAccountKind;

        struct DiagnosticsGuard;
        impl Drop for DiagnosticsGuard {
            fn drop(&mut self) {
                xbabel_core::diagnostics::clear_installed_for_test();
            }
        }

        let token = "eyJhbGciOi-teams-access-token";
        let cookie = "ESTSAUTH=teams-session-cookie";
        let client_secret = "google-client-secret-value";

        let dir = tempfile::tempdir().expect("tempdir");
        xbabel_core::diagnostics::clear_installed_for_test();
        let _guard = DiagnosticsGuard;
        xbabel_core::diagnostics::install_in(dir.path());

        let config_path = dir.path().join("config.toml");
        let sqlite_path = dir.path().join("hub.sqlite");
        let store = SqliteHubStore::open(&sqlite_path).expect("sqlite");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(config_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let teams = hub
            .add_teams_account("Example AG", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&teams.account_id),
                token,
            )
            .expect("graph token");
        let google = hub
            .add_google_calendar_sources(
                "Google Work".into(),
                Some("joe@work.example".into()),
                ContextKind::Work,
                &GoogleOAuthSecret {
                    client_id: "gcal-client-id".into(),
                    client_secret: Some(client_secret.into()),
                    refresh_token: "1//original-refresh".into(),
                    token_endpoint: None,
                },
                "https://www.googleapis.com/calendar/v3",
                vec![GoogleCalendarInfo {
                    id: "primary".into(),
                    summary: "Arbeit".into(),
                    primary: true,
                    writable: true,
                    background_color: Some("#4285F4".into()),
                }],
            )
            .expect("google");
        let google_id = google[0].account_id.clone();

        hub.arm_settings_account_removal(&teams.account_id)
            .expect("arm teams");
        hub.commit_settings_account_removal()
            .expect("disconnect teams");
        hub.arm_settings_account_removal(&google_id)
            .expect("arm google");
        hub.commit_settings_account_removal()
            .expect("disconnect google");

        let config_text = std::fs::read_to_string(&config_path).expect("config.toml");
        let sqlite_bytes = std::fs::read(&sqlite_path).expect("sqlite bytes");
        let sqlite_text = String::from_utf8_lossy(&sqlite_bytes);
        let log_path = dir.path().join("diagnostics.log");
        let log_text = std::fs::read_to_string(&log_path).unwrap_or_default();
        for secret in [token, cookie, client_secret] {
            assert!(!config_text.contains(secret), "{secret}");
            assert!(!sqlite_text.contains(secret), "{secret}");
            assert!(!log_text.contains(secret), "{secret}");
        }
    }

    #[test]
    fn arming_calendar_source_removal_deletes_nothing() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
            UnifiedEvent,
        };
        use xbabel_store::{AccountConfig, HubStore};

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-teams-1";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-only".into(),
                ical_uid: Some("uid-only".into()),
                title: "Stand-up".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                all_day_date: None,
                all_day_end_date: None,
                description: None,
                location: None,
                source_accounts: vec![account_id.clone()],
                source_ids: vec![source_id.into()],
                read_only: false,
                rsvp_status: None,
                remote_href: None,
                etag: None,
                meeting_links: Vec::new(),
            })
            .expect("seed event");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&account_id),
                "graph-token-stays",
            )
            .expect("secret");

        let question = hub.arm_settings_source_removal(source_id).expect("armed");
        assert_eq!(question.source_id, source_id);
        assert_eq!(question.label, "Kalender");

        assert_eq!(hub.config().calendar_sources.len(), 1);
        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(
            hub.secrets()
                .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
                .expect("secret read")
                .as_deref(),
            Some("graph-token-stays")
        );
        assert_eq!(hub.visible_events().len(), 1);
        assert_eq!(hub.visible_events()[0].id, "ev-only");
    }

    #[test]
    fn switched_off_calendar_source_can_be_armed_for_removal() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-off";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Aus".into(),
                color_hex: "#60A5FA".into(),
                enabled: false,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let question = hub.arm_settings_source_removal(source_id).expect("armed");
        assert_eq!(question.source_id, source_id);
        assert!(!hub.config().calendar_sources[0].enabled);
    }

    #[test]
    fn read_only_calendar_source_can_be_armed_for_removal() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let account_id = AccountId("ics:1".into());
        let source_id = "src-ics";
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Work,
                name: "Feiertage ZH".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let question = hub.arm_settings_source_removal(source_id).expect("armed");
        assert_eq!(question.source_id, source_id);
        assert!(!hub.config().calendar_sources[0].writable);
    }

    #[test]
    fn arming_mail_source_removal_deletes_nothing() {
        use xbabel_core::{AccountId, ContextKind, MailSourceConfig, MailSourceKind};

        let account_id = AccountId("imap:1".into());
        let source_id = "mail-1";
        let config = HubConfig {
            mail_sources: vec![MailSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Posteingang".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.secrets_mut()
            .set_secret(&imap_secret_key(&account_id, source_id), "imap-secret")
            .expect("secret");

        let question = hub.arm_settings_source_removal(source_id).expect("armed");
        assert_eq!(question.source_id, source_id);
        assert_eq!(question.kind, SettingsSourceKind::Mail);
        assert_eq!(hub.config().mail_sources.len(), 1);
        assert_eq!(
            hub.secrets()
                .get_secret(&imap_secret_key(&account_id, source_id))
                .expect("secret read")
                .as_deref(),
            Some("imap-secret")
        );
    }

    #[test]
    fn arming_address_book_source_removal_deletes_nothing() {
        use xbabel_core::{AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind};

        let account_id = AccountId("carddav:1".into());
        let source_id = "ab-1";
        let config = HubConfig {
            address_book_sources: vec![AddressBookSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Kontakte".into(),
                enabled: true,
                url: "https://contacts.example.ch".into(),
                username: Some("joe".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.secrets_mut()
            .set_secret(
                &carddav_secret_key(&account_id, source_id),
                "carddav-secret",
            )
            .expect("secret");

        let question = hub.arm_settings_source_removal(source_id).expect("armed");
        assert_eq!(question.source_id, source_id);
        assert_eq!(question.kind, SettingsSourceKind::AddressBook);
        assert_eq!(hub.config().address_book_sources.len(), 1);
        assert_eq!(
            hub.secrets()
                .get_secret(&carddav_secret_key(&account_id, source_id))
                .expect("secret read")
                .as_deref(),
            Some("carddav-secret")
        );
    }

    #[test]
    fn cancelling_source_removal_clears_the_question_and_keeps_the_source() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
            UnifiedEvent,
        };
        use xbabel_store::{AccountConfig, HubStore};

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-teams-1";
        let sibling_id = "src-teams-2";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: source_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: sibling_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Ferien".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/ferien".into(),
                    username: Some("joe@example.com".into()),
                },
            ],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-only".into(),
                ical_uid: Some("uid-only".into()),
                title: "Stand-up".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                all_day_date: None,
                all_day_end_date: None,
                description: None,
                location: None,
                source_accounts: vec![account_id.clone()],
                source_ids: vec![source_id.into()],
                read_only: false,
                rsvp_status: None,
                remote_href: None,
                etag: None,
                meeting_links: Vec::new(),
            })
            .expect("seed event");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&account_id),
                "graph-token-stays",
            )
            .expect("secret");
        hub.arm_settings_source_removal(source_id).expect("armed");

        hub.cancel_settings_source_removal();

        assert!(hub.settings_source_removal_question().is_none());
        assert_eq!(hub.config().calendar_sources.len(), 2);
        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(
            hub.secrets()
                .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
                .expect("secret read")
                .as_deref(),
            Some("graph-token-stays")
        );
        assert_eq!(hub.visible_events().len(), 1);
    }

    #[test]
    fn committing_calendar_source_removal_keeps_siblings_account_session_and_account_secret() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-teams-1";
        let sibling_id = "src-teams-2";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: source_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: sibling_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Ferien".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/ferien".into(),
                    username: Some("joe@example.com".into()),
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&account_id),
                "graph-token-stays",
            )
            .expect("secret");
        hub.mark_session_teams_client(&account_id);
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);

        hub.arm_settings_source_removal(source_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert!(hub.settings_source_removal_question().is_none());
        assert_eq!(
            hub.config()
                .calendar_sources
                .iter()
                .map(|source| source.id.as_str())
                .collect::<Vec<_>>(),
            vec![sibling_id]
        );
        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(hub.config().accounts[0].id, account_id);
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
        assert_eq!(
            hub.secrets()
                .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
                .expect("secret read")
                .as_deref(),
            Some("graph-token-stays")
        );
    }

    #[test]
    fn committing_mail_source_removal_drops_its_imap_secret_and_keeps_account_secret() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, MailSourceConfig,
            MailSourceKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("acct:mixed".into());
        let mail_id = "mail-1";
        let cal_id = "cal-1";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Gemischt".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: cal_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://cal.example.ch".into(),
                username: Some("joe".into()),
            }],
            mail_sources: vec![MailSourceConfig {
                id: mail_id.into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Posteingang".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.secrets_mut()
            .set_secret(&caldav_secret_key(&account_id), "account-secret")
            .expect("account secret");
        hub.secrets_mut()
            .set_secret(&imap_secret_key(&account_id, mail_id), "imap-secret")
            .expect("imap secret");

        hub.arm_settings_source_removal(mail_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert!(hub.config().mail_sources.is_empty());
        assert_eq!(hub.config().calendar_sources.len(), 1);
        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(
            hub.secrets()
                .get_secret(&caldav_secret_key(&account_id))
                .expect("account secret read")
                .as_deref(),
            Some("account-secret")
        );
        assert_eq!(
            hub.secrets()
                .get_secret(&imap_secret_key(&account_id, mail_id))
                .expect("imap secret read"),
            None
        );
    }

    #[test]
    fn committing_calendar_source_removal_drops_events_that_used_only_that_source() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
            UnifiedEvent,
        };
        use xbabel_store::{AccountConfig, HubStore};

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-drop";
        let sibling_id = "src-keep";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: source_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Drop".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: sibling_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Keep".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/keep".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-only".into(),
                ical_uid: Some("uid-only".into()),
                title: "Only dropped".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                all_day_date: None,
                all_day_end_date: None,
                description: None,
                location: None,
                source_accounts: vec![account_id.clone()],
                source_ids: vec![source_id.into()],
                read_only: false,
                rsvp_status: None,
                remote_href: None,
                etag: None,
                meeting_links: Vec::new(),
            })
            .expect("seed");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

        hub.arm_settings_source_removal(source_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert!(hub.visible_events().is_empty());
    }

    #[test]
    fn committing_calendar_source_removal_keeps_merged_events_without_that_source() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
            UnifiedEvent,
        };
        use xbabel_store::{AccountConfig, HubStore};

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-drop";
        let sibling_id = "src-keep";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: source_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Drop".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: sibling_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Keep".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/keep".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-merged".into(),
                ical_uid: Some("uid-merged".into()),
                title: "Merged".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                all_day_date: None,
                all_day_end_date: None,
                description: None,
                location: None,
                source_accounts: vec![account_id.clone()],
                source_ids: vec![source_id.into(), sibling_id.into()],
                read_only: false,
                rsvp_status: None,
                remote_href: None,
                etag: None,
                meeting_links: Vec::new(),
            })
            .expect("seed");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

        hub.arm_settings_source_removal(source_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        let events = hub.visible_events();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, "ev-merged");
        assert_eq!(events[0].source_ids, vec![sibling_id]);
    }

    #[test]
    fn committing_mail_source_removal_drops_its_mail_messages() {
        use xbabel_core::{
            AccountId, ContextFilter, ContextKind, MailMessage, MailSourceConfig, MailSourceKind,
        };

        let account_id = AccountId("imap:1".into());
        let mail_id = "mail-drop";
        let keep_id = "mail-keep";
        let config = HubConfig {
            mail_sources: vec![
                MailSourceConfig {
                    id: mail_id.into(),
                    account_id: account_id.clone(),
                    kind: MailSourceKind::Imap,
                    context: ContextKind::Work,
                    name: "Drop".into(),
                    enabled: true,
                    url: "imap.example.ch".into(),
                    username: Some("joe".into()),
                    imap_port: Some(993),
                },
                MailSourceConfig {
                    id: keep_id.into(),
                    account_id: account_id.clone(),
                    kind: MailSourceKind::Imap,
                    context: ContextKind::Work,
                    name: "Keep".into(),
                    enabled: true,
                    url: "imap2.example.ch".into(),
                    username: Some("joe".into()),
                    imap_port: Some(993),
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        let person_id = hub
            .person_mail_index_mut()
            .ensure_person_for_email("Ada", "ada@ch.example.com");
        hub.person_mail_index_mut().ingest_mail(vec![
            MailMessage {
                id: "m-drop".into(),
                source_id: mail_id.into(),
                context: ContextKind::Work,
                subject: "Gone".into(),
                snippet: "bye".into(),
                sent_at_epoch_secs: 1_700_000_000,
                from: vec!["ada@ch.example.com".into()],
                to: vec!["joe@ch.example.com".into()],
                cc: Vec::new(),
                bcc: Vec::new(),
                body: None,
                attachments: Vec::new(),
            },
            MailMessage {
                id: "m-keep".into(),
                source_id: keep_id.into(),
                context: ContextKind::Work,
                subject: "Stays".into(),
                snippet: "hi".into(),
                sent_at_epoch_secs: 1_700_000_100,
                from: vec!["ada@ch.example.com".into()],
                to: vec!["joe@ch.example.com".into()],
                cc: Vec::new(),
                bcc: Vec::new(),
                body: None,
                attachments: Vec::new(),
            },
        ]);

        hub.arm_settings_source_removal(mail_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        let subjects: Vec<_> = hub
            .person_mail_index()
            .history_for(&person_id, ContextFilter::All, 1_700_100_000)
            .into_iter()
            .map(|message| message.subject)
            .collect();
        assert_eq!(subjects, vec!["Stays".to_string()]);
    }

    #[test]
    fn committing_address_book_source_removal_keeps_people_from_another_source() {
        use xbabel_core::{
            AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind,
            ContextKind,
        };

        let account_id = AccountId("carddav:1".into());
        let drop_id = "ab-drop";
        let keep_id = "ab-keep";
        let config = HubConfig {
            address_book_sources: vec![
                AddressBookSourceConfig {
                    id: drop_id.into(),
                    account_id: account_id.clone(),
                    kind: AddressBookSourceKind::CardDav,
                    context: ContextKind::Work,
                    name: "Drop".into(),
                    enabled: true,
                    url: "https://contacts.example.ch/drop".into(),
                    username: Some("joe".into()),
                },
                AddressBookSourceConfig {
                    id: keep_id.into(),
                    account_id: account_id.clone(),
                    kind: AddressBookSourceKind::CardDav,
                    context: ContextKind::Work,
                    name: "Keep".into(),
                    enabled: true,
                    url: "https://contacts.example.ch/keep".into(),
                    username: Some("joe".into()),
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.person_mail_index_mut().ingest_address_book(vec![
            AddressBookEntry {
                source_id: drop_id.into(),
                display_name: "Ada".into(),
                emails: vec!["ada@ch.example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: keep_id.into(),
                display_name: "Ada".into(),
                emails: vec!["ada@ch.example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
        ]);

        hub.arm_settings_source_removal(drop_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert_eq!(hub.person_mail_index().people().len(), 1);
        assert_eq!(
            hub.person_mail_index().people()[0].emails,
            vec!["ada@ch.example.com".to_string()]
        );
    }

    #[test]
    fn committing_address_book_source_removal_drops_people_only_from_that_source() {
        use xbabel_core::{
            AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind,
            ContextKind,
        };

        let account_id = AccountId("carddav:1".into());
        let drop_id = "ab-drop";
        let keep_id = "ab-keep";
        let config = HubConfig {
            address_book_sources: vec![
                AddressBookSourceConfig {
                    id: drop_id.into(),
                    account_id: account_id.clone(),
                    kind: AddressBookSourceKind::CardDav,
                    context: ContextKind::Work,
                    name: "Drop".into(),
                    enabled: true,
                    url: "https://contacts.example.ch/drop".into(),
                    username: Some("joe".into()),
                },
                AddressBookSourceConfig {
                    id: keep_id.into(),
                    account_id: account_id.clone(),
                    kind: AddressBookSourceKind::CardDav,
                    context: ContextKind::Work,
                    name: "Keep".into(),
                    enabled: true,
                    url: "https://contacts.example.ch/keep".into(),
                    username: Some("joe".into()),
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.person_mail_index_mut().ingest_address_book(vec![
            AddressBookEntry {
                source_id: drop_id.into(),
                display_name: "Only Drop".into(),
                emails: vec!["only@ch.example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: keep_id.into(),
                display_name: "Keeper".into(),
                emails: vec!["keep@ch.example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
        ]);

        hub.arm_settings_source_removal(drop_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        let emails: Vec<_> = hub
            .person_mail_index()
            .people()
            .iter()
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        assert_eq!(emails, vec!["keep@ch.example.com".to_string()]);
    }

    #[test]
    fn committing_address_book_source_removal_keeps_person_identified_by_remaining_mail() {
        use xbabel_core::{
            AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind,
            ContextKind, MailMessage, MailSourceConfig, MailSourceKind,
        };

        let account_id = AccountId("google:1".into());
        let ab_id = "ab-drop";
        let mail_id = "mail-keep";
        let config = HubConfig {
            mail_sources: vec![MailSourceConfig {
                id: mail_id.into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Gmail,
                context: ContextKind::Work,
                name: "Postfach".into(),
                enabled: true,
                url: "gmail".into(),
                username: None,
                imap_port: None,
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: ab_id.into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::GooglePeople,
                context: ContextKind::Work,
                name: "Kontakte".into(),
                enabled: true,
                url: "people".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: ab_id.into(),
                display_name: "Ada".into(),
                emails: vec!["ada@ch.example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "m-keep".into(),
            source_id: mail_id.into(),
            context: ContextKind::Work,
            subject: "Hallo".into(),
            snippet: "hi".into(),
            sent_at_epoch_secs: 1_700_000_000,
            from: vec!["ada@ch.example.com".into()],
            to: vec!["joe@ch.example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        }]);

        hub.arm_settings_source_removal(ab_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert!(
            hub.person_mail_index()
                .resolve_by_email("ada@ch.example.com")
                .is_some()
        );
    }

    #[test]
    fn committing_mail_source_removal_drops_mail_only_person() {
        use xbabel_core::{AccountId, ContextKind, MailMessage, MailSourceConfig, MailSourceKind};

        let account_id = AccountId("imap:1".into());
        let mail_id = "mail-only";
        let config = HubConfig {
            mail_sources: vec![MailSourceConfig {
                id: mail_id.into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Postfach".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.person_mail_index_mut()
            .ensure_person_for_email("Ada", "ada@ch.example.com");
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "m-only".into(),
            source_id: mail_id.into(),
            context: ContextKind::Work,
            subject: "Nur hier".into(),
            snippet: "bye".into(),
            sent_at_epoch_secs: 1_700_000_000,
            from: vec!["ada@ch.example.com".into()],
            to: vec!["joe@ch.example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        }]);

        hub.arm_settings_source_removal(mail_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert!(hub.person_mail_index().people().is_empty());
    }

    #[test]
    fn armed_source_removal_names_the_source_and_loss_of_local_stock() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-teams-1";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let question = hub.arm_settings_source_removal(source_id).expect("armed");
        assert_eq!(question.label, "Kalender");
        assert_eq!(
            question.prompt,
            "«Kalender»: der lokale Bestand dieser Quelle geht verloren."
        );

        hub.resolve_interface_language("en");
        let question = hub.settings_source_removal_question().expect("still armed");
        assert_eq!(
            question.prompt,
            "«Kalender»: the local stock of this source will go away."
        );
    }

    #[test]
    fn toggling_or_recoloring_an_armed_source_does_not_disarm_removal() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-teams-1";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.arm_settings_source_removal(source_id).expect("armed");

        hub.toggle_calendar_source(source_id, false)
            .expect("toggle");
        hub.set_source_color(source_id, "#F59E0B").expect("color");

        let question = hub.settings_source_removal_question().expect("still armed");
        assert_eq!(question.source_id, source_id);
        assert!(!hub.config().calendar_sources[0].enabled);
        assert_eq!(hub.config().calendar_sources[0].color_hex, "#F59E0B");
    }

    #[test]
    fn account_card_source_rows_expose_removal_for_calendar_mail_and_address_book() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
            CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("acct:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Gemischt".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "cal-1".into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://cal.example.ch".into(),
                username: Some("joe".into()),
            }],
            mail_sources: vec![MailSourceConfig {
                id: "mail-1".into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Posteingang".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "ab-1".into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Kontakte".into(),
                enabled: true,
                url: "https://contacts.example.ch".into(),
                username: Some("joe".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.select_settings_account(account_id.clone());
        let detail = hub.settings_account_detail().expect("detail");
        assert!(detail.calendar_sources[0].can_remove);
        assert!(detail.mail_sources[0].can_remove);
        assert!(detail.address_book_sources[0].can_remove);

        hub.arm_settings_source_removal("cal-1").expect("arm cal");
        let detail = hub.settings_account_detail().expect("armed cal");
        assert!(detail.calendar_sources[0].removal_armed);
        assert!(!detail.mail_sources[0].removal_armed);
    }

    #[test]
    fn armed_last_source_removal_of_source_only_account_names_account_leaving_and_secrets() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let account_id = AccountId("ics:orphan".into());
        let source_id = "cal-orphan";
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Feiertage ZH".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let question = hub.arm_settings_source_removal(source_id).expect("armed");
        assert_eq!(question.label, "Feiertage ZH");
        assert_eq!(
            question.prompt,
            "«Feiertage ZH»: der lokale Bestand dieser Quelle geht verloren. Das Konto «Feiertage ZH» verlässt die Liste und seine Geheimnisse gehen verloren."
        );

        hub.resolve_interface_language("en");
        let question = hub.settings_source_removal_question().expect("still armed");
        assert_eq!(
            question.prompt,
            "«Feiertage ZH»: the local stock of this source will go away. The Account «Feiertage ZH» leaves the list and its secrets go."
        );
    }

    #[test]
    fn committing_last_source_of_source_only_account_removes_list_row_and_secrets() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let account_id = AccountId("caldav:orphan".into());
        let source_id = "cal-orphan";
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Work,
                name: "Privatkalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://cal.example.ch".into(),
                username: Some("joe".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.secrets_mut()
            .set_secret(&caldav_secret_key(&account_id), "account-secret")
            .expect("secret");
        assert_eq!(hub.settings_account_count(), 1);

        hub.arm_settings_source_removal(source_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert!(hub.settings_source_removal_question().is_none());
        assert!(hub.config().calendar_sources.is_empty());
        assert_eq!(hub.settings_account_count(), 0);
        assert_eq!(
            hub.secrets()
                .get_secret(&caldav_secret_key(&account_id))
                .expect("secret read"),
            None
        );
    }

    #[test]
    fn source_removal_question_omits_account_leaving_when_account_stays() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let sibling_id = AccountId("ics:siblings".into());
        let configured_id = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: configured_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "ics-a".into(),
                    account_id: sibling_id.clone(),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Personal,
                    name: "Feiertage ZH".into(),
                    color_hex: "#475569".into(),
                    enabled: true,
                    writable: false,
                    url: "https://feiertage.ch/zh.ics".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "ics-b".into(),
                    account_id: sibling_id.clone(),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Personal,
                    name: "Schulferien".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: false,
                    url: "https://feiertage.ch/schulferien.ics".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "teams-cal".into(),
                    account_id: configured_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let sibling_question = hub
            .arm_settings_source_removal("ics-a")
            .expect("arm sibling");
        assert_eq!(
            sibling_question.prompt,
            "«Feiertage ZH»: der lokale Bestand dieser Quelle geht verloren."
        );
        assert!(!sibling_question.prompt.contains("verlässt die Liste"));
        hub.commit_settings_source_removal()
            .expect("commit sibling");
        assert_eq!(hub.settings_account_count(), 2);
        assert!(
            hub.collect_settings_account_summaries()
                .iter()
                .any(|summary| summary.account_id == sibling_id)
        );

        let configured_question = hub
            .arm_settings_source_removal("teams-cal")
            .expect("arm configured");
        assert_eq!(
            configured_question.prompt,
            "«Kalender»: der lokale Bestand dieser Quelle geht verloren."
        );
        assert!(!configured_question.prompt.contains("verlässt die Liste"));
        hub.commit_settings_source_removal()
            .expect("commit configured");
        assert_eq!(hub.settings_account_count(), 2);
        assert!(
            hub.collect_settings_account_summaries()
                .iter()
                .any(|summary| summary.account_id == configured_id)
        );
        assert!(
            hub.config()
                .calendar_sources
                .iter()
                .all(|source| source.id != "teams-cal")
        );
        assert_eq!(hub.config().accounts.len(), 1);
    }

    #[test]
    fn arming_source_removal_disarms_account_and_other_source_and_deletes_nothing() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let first_id = "cal-first";
        let second_id = "cal-second";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: first_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: second_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Feiertage".into(),
                    color_hex: "#475569".into(),
                    enabled: true,
                    writable: false,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/holidays".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.secrets_mut()
            .set_secret(&caldav_secret_key(&account_id), "stays")
            .expect("secret");
        hub.select_settings_account(account_id.clone());
        hub.arm_settings_account_removal(&account_id)
            .expect("arm account");
        hub.arm_settings_source_removal(first_id)
            .expect("arm first source");

        assert!(hub.settings_account_removal_question().is_none());
        let first = hub
            .settings_source_removal_question()
            .expect("first source armed");
        assert_eq!(first.source_id, first_id);

        hub.arm_settings_source_removal(second_id)
            .expect("arm second source");
        let second = hub
            .settings_source_removal_question()
            .expect("second source armed");
        assert_eq!(second.source_id, second_id);
        assert!(hub.settings_account_removal_question().is_none());

        let detail = hub.settings_account_detail().expect("detail");
        assert!(!detail.calendar_sources[0].removal_armed);
        assert!(detail.calendar_sources[1].removal_armed);
        assert!(!detail.actions.contains(&SettingsAccountAction::Disconnect));
        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(hub.config().calendar_sources.len(), 2);
        assert_eq!(
            hub.secrets()
                .get_secret(&caldav_secret_key(&account_id))
                .expect("secret read")
                .as_deref(),
            Some("stays")
        );
    }

    #[test]
    fn commit_settings_source_removal_without_arm_returns_not_armed() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        let err = hub
            .commit_settings_source_removal()
            .expect_err("unarmed commit must fail");
        assert_eq!(err.message, hub.settings_source_removal_not_armed());
        assert!(hub.settings_source_removal_question().is_none());
    }

    #[test]
    fn arming_account_removal_disarms_source_and_keeps_disconnect_on_card() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let source_id = "cal-1";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.secrets_mut()
            .set_secret(&caldav_secret_key(&account_id), "stays")
            .expect("secret");
        hub.select_settings_account(account_id.clone());
        hub.arm_settings_source_removal(source_id)
            .expect("arm source");

        hub.arm_settings_account_removal(&account_id)
            .expect("arm account");

        assert!(hub.settings_source_removal_question().is_none());
        let account_question = hub
            .settings_account_removal_question()
            .expect("account armed");
        assert_eq!(account_question.account_id, account_id);

        let detail = hub.settings_account_detail().expect("detail");
        assert!(!detail.calendar_sources[0].removal_armed);
        assert!(detail.actions.contains(&SettingsAccountAction::Disconnect));
        assert!(
            detail
                .actions
                .contains(&SettingsAccountAction::CancelRemoval)
        );
        assert_eq!(hub.config().accounts.len(), 1);
        assert_eq!(hub.config().calendar_sources.len(), 1);
        assert_eq!(hub.config().calendar_sources[0].id, source_id);
        assert_eq!(
            hub.secrets()
                .get_secret(&caldav_secret_key(&account_id))
                .expect("secret read")
                .as_deref(),
            Some("stays")
        );
    }

    #[test]
    fn set_context_default_calendar_rejects_a_switched_off_source() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-off";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Aus".into(),
                color_hex: "#60A5FA".into(),
                enabled: false,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            }],
            work_default_calendar_id: None,
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let err = hub
            .set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
            .expect_err("switched-off source must not become the default");
        assert!(hub.config().work_default_calendar_id.is_none(), "{err}");
    }

    #[test]
    fn set_context_default_calendar_rejects_a_read_only_source() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let account_id = AccountId("ics:1".into());
        let source_id = "src-ro";
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Work,
                name: "Feiertage CH".into(),
                color_hex: "#F59E0B".into(),
                enabled: true,
                writable: false,
                url: "https://example.ch/holidays.ics".into(),
                username: None,
            }],
            work_default_calendar_id: None,
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let err = hub
            .set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
            .expect_err("read-only source must not become the default");
        assert!(hub.config().work_default_calendar_id.is_none(), "{err}");
    }

    #[test]
    fn set_context_default_calendar_rejects_a_source_of_the_other_context() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:personal:1".into());
        let source_id = "src-personal";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: source_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Personal,
                name: "Privatkalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            }],
            work_default_calendar_id: None,
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let err = hub
            .set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
            .expect_err("Personal source must not become the Work default");
        assert!(hub.config().work_default_calendar_id.is_none(), "{err}");
    }

    #[test]
    fn account_card_and_context_choice_set_the_same_context_default() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let source_id = "src-work";
        let other_id = "src-other";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: source_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: other_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Pikett".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                    username: None,
                },
            ],
            work_default_calendar_id: None,
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.select_settings_account(account_id.clone());

        hub.set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
            .expect("Context choice and Account card share this API");

        assert_eq!(
            hub.config().work_default_calendar_id.as_deref(),
            Some(source_id)
        );
        let detail = hub.settings_account_detail().expect("detail");
        assert!(detail.calendar_sources[0].default_for_work);
        assert!(!detail.calendar_sources[0].can_set_as_default);
        assert!(!detail.calendar_sources[1].default_for_work);
        assert!(detail.calendar_sources[1].can_set_as_default);
    }

    #[test]
    fn switching_off_the_current_default_clears_it_and_selects_no_other() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let default_id = "src-default";
        let other_id = "src-other";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: default_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: other_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Pikett".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                    username: None,
                },
            ],
            work_default_calendar_id: Some(default_id.into()),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        hub.toggle_calendar_source(default_id, false)
            .expect("switch off");

        assert!(hub.config().work_default_calendar_id.is_none());
        assert_eq!(
            hub.config()
                .calendar_sources
                .iter()
                .find(|source| source.id == other_id)
                .map(|source| source.enabled),
            Some(true)
        );
    }

    #[test]
    fn removing_the_current_default_clears_it_and_selects_no_other() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let default_id = "src-default";
        let other_id = "src-other";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: default_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: other_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Pikett".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                    username: None,
                },
            ],
            work_default_calendar_id: Some(default_id.into()),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.arm_settings_source_removal(default_id).expect("armed");
        hub.commit_settings_source_removal().expect("commit");

        assert!(hub.config().work_default_calendar_id.is_none());
        assert_eq!(
            hub.config()
                .calendar_sources
                .iter()
                .map(|source| source.id.as_str())
                .collect::<Vec<_>>(),
            vec![other_id]
        );
    }

    #[test]
    fn armed_source_removal_mentions_default_loss_only_when_source_is_default() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let default_id = "src-default";
        let other_id = "src-other";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: default_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: other_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Pikett".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                    username: None,
                },
            ],
            work_default_calendar_id: Some(default_id.into()),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let default_question = hub
            .arm_settings_source_removal(default_id)
            .expect("armed default");
        assert_eq!(
            default_question.prompt,
            "«Kalender»: der lokale Bestand dieser Quelle geht verloren. Der Standard dieses Kontexts geht verloren."
        );
        assert!(
            !default_question.prompt.contains("Pikett"),
            "must not name a successor"
        );

        let other_question = hub
            .arm_settings_source_removal(other_id)
            .expect("armed other");
        assert_eq!(
            other_question.prompt,
            "«Pikett»: der lokale Bestand dieser Quelle geht verloren."
        );
    }

    #[test]
    fn setting_the_default_leaves_an_armed_source_question_armed() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let armed_id = "src-armed";
        let default_id = "src-default";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: armed_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: default_id.into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Pikett".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.arm_settings_source_removal(armed_id).expect("armed");

        hub.set_context_default_calendar(ContextKind::Work, Some(default_id.into()))
            .expect("set default");

        let question = hub.settings_source_removal_question().expect("still armed");
        assert_eq!(question.source_id, armed_id);
        assert_eq!(
            hub.config().work_default_calendar_id.as_deref(),
            Some(default_id)
        );
    }

    #[test]
    fn work_default_calendar_choices_exclude_personal_and_ineligible_sources() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let work_id = AccountId("teams:org:1".into());
        let personal_id = AccountId("teams:personal:1".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work_id.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal_id.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-work".into(),
                    account_id: work_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Arbeit".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-off".into(),
                    account_id: work_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Aus".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: false,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/off".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-ro".into(),
                    account_id: work_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Nur lesen".into(),
                    color_hex: "#F59E0B".into(),
                    enabled: true,
                    writable: false,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/ro".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-personal".into(),
                    account_id: personal_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Personal,
                    name: "Privat".into(),
                    color_hex: "#A78BFA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let work_ids: Vec<_> = hub
            .settings_eligible_default_calendars(ContextKind::Work)
            .into_iter()
            .map(|source| source.source_id)
            .collect();
        assert_eq!(work_ids, vec!["src-work".to_string()]);

        let personal_ids: Vec<_> = hub
            .settings_eligible_default_calendars(ContextKind::Personal)
            .into_iter()
            .map(|source| source.source_id)
            .collect();
        assert_eq!(personal_ids, vec!["src-personal".to_string()]);
    }

    #[test]
    fn mixed_list_and_default_choice_rows_include_the_account_hub_label() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let work_id = AccountId("teams:org:1".into());
        let personal_id = AccountId("teams:personal:1".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work_id.clone(),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal_id.clone(),
                    display_name: "Microsoft Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-work".into(),
                    account_id: work_id,
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-personal".into(),
                    account_id: personal_id,
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Personal,
                    name: "Kalender".into(),
                    color_hex: "#A78BFA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");

        let mixed = hub.settings_mixed_calendar_rows();
        assert_eq!(mixed.len(), 2);
        assert_eq!(mixed[0].name, "Kalender");
        assert_eq!(mixed[0].account_label, "Example AG");
        assert_eq!(mixed[1].name, "Kalender");
        assert_eq!(mixed[1].account_label, "Microsoft Privat");

        let work_choice = hub.settings_eligible_default_calendars(ContextKind::Work);
        assert_eq!(work_choice.len(), 1);
        assert_eq!(work_choice[0].name, "Kalender");
        assert_eq!(work_choice[0].account_label, "Example AG");

        let personal_choice = hub.settings_eligible_default_calendars(ContextKind::Personal);
        assert_eq!(personal_choice.len(), 1);
        assert_eq!(personal_choice[0].name, "Kalender");
        assert_eq!(personal_choice[0].account_label, "Microsoft Privat");
    }

    #[test]
    fn account_card_calendar_rows_omit_account_label_and_keep_distinct_colors() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let account_id = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-a".into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-b".into(),
                    account_id: account_id.clone(),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#F59E0B".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/b".into(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot");
        hub.select_settings_account(account_id);

        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.calendar_sources.len(), 2);
        assert_eq!(detail.calendar_sources[0].name, "Kalender");
        assert_eq!(detail.calendar_sources[1].name, "Kalender");
        assert!(detail.calendar_sources[0].account_label.is_none());
        assert!(detail.calendar_sources[1].account_label.is_none());
        assert_eq!(detail.calendar_sources[0].color_hex, "#60A5FA");
        assert_eq!(detail.calendar_sources[1].color_hex, "#F59E0B");
    }
}
