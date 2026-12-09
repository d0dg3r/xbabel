//! The Graph access token of each running Teams **Session** reaches the keyring off the tick.
//! The page read runs in the background of the Teams **Session** manager (ADR-0004 / ADR-0018).

use xbabel_teams::session::install_runtime_graph_token;

use super::*;

impl HubController {
    /// The 15-second round: starts a background Graph access token read per running Teams
    /// **Session**. It never waits for a page.
    pub(crate) fn refresh_teams_graph_tokens(&mut self) {
        let accounts: Vec<AccountId> = self
            .teams_session_specs()
            .into_iter()
            .map(|spec| spec.account_id)
            .collect();
        let Some(runtime) = self.teams_runtime.as_mut() else {
            return;
        };
        for account_id in &accounts {
            if runtime.launch_mode(account_id).is_some() {
                runtime.begin_graph_token_read(account_id);
            }
        }
    }

    /// Every tick: writes the Graph access tokens whose background read finished. A token
    /// equal to the last one written for that **Account** in this run is not written again,
    /// unless something else wrote or deleted that keyring entry since (an **Account** removal, a
    /// **HubBackup** import, the start). A read that finds no token deletes the keyring entry.
    pub(crate) fn take_teams_graph_tokens(&mut self) {
        let Some(runtime) = self.teams_runtime.as_mut() else {
            return;
        };
        for (account_id, read) in runtime.take_graph_token_reads() {
            self.note_graph_token_read(&account_id, matches!(read, Ok(Some(_))));
            match read {
                Ok(Some(token)) => {
                    let key = xbabel_core::outlook_graph_secret_key(&account_id);
                    let unchanged = (token.clone(), self.secrets.writes_to(&key));
                    if self.written_graph_tokens.get(&account_id) == Some(&unchanged) {
                        continue;
                    }
                    if install_runtime_graph_token(&mut self.secrets, &account_id, &token).is_ok() {
                        let written = self.secrets.writes_to(&key);
                        self.written_graph_tokens
                            .insert(account_id, (token, written));
                    }
                }
                Ok(None) => {
                    self.written_graph_tokens.remove(&account_id);
                    let _ = self
                        .secrets
                        .delete_secret(&xbabel_core::outlook_graph_secret_key(&account_id));
                }
                Err(_) => {}
            }
        }
    }
}
