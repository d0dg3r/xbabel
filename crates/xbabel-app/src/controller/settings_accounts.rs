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
#[path = "settings_accounts_tests/mod.rs"]
mod tests;
