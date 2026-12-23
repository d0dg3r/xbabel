mod account_reauthentication;
mod accounts;
mod backup;
mod connect_inputs;
mod google_sign_in;
mod invitation_calendar;
mod news_feeds;
mod onboarding;
mod pages;
mod source_connect;
mod studio;
mod studio_cards;

pub(crate) use connect_inputs::OnboardingConnectInputs;
pub(crate) use invitation_calendar::SmtpHostField;
pub(crate) use news_feeds::NewsFeedsUiState;

use super::*;
use xbabel_store::CalendarSourceConfig;

fn onboarding_kind_from_mode(mode: OnboardingMode) -> OnboardingProviderKind {
    match mode {
        OnboardingMode::TeamsOrg => OnboardingProviderKind::TeamsOrg,
        OnboardingMode::TeamsPersonal => OnboardingProviderKind::TeamsPersonal,
        OnboardingMode::GoogleCalendar => OnboardingProviderKind::GoogleWorkspace,
        OnboardingMode::AppleIcloud => OnboardingProviderKind::AppleIcloud,
        OnboardingMode::Nextcloud => OnboardingProviderKind::Nextcloud,
        OnboardingMode::CustomCaldav => OnboardingProviderKind::CustomCaldav,
        OnboardingMode::IcsFeed => OnboardingProviderKind::Ics,
        OnboardingMode::SlackChat => OnboardingProviderKind::Slack,
        OnboardingMode::MatrixChat => OnboardingProviderKind::Matrix,
        OnboardingMode::TalkChat => OnboardingProviderKind::NextcloudTalk,
        OnboardingMode::SipAccount => OnboardingProviderKind::SipVoip,
        OnboardingMode::ImapMail => OnboardingProviderKind::Imap,
        OnboardingMode::CardDavContacts => OnboardingProviderKind::CardDav,
        OnboardingMode::ChatPlugin => OnboardingProviderKind::IpcPlugin,
    }
}

fn onboarding_mode_from_kind(kind: OnboardingProviderKind) -> OnboardingMode {
    match kind {
        OnboardingProviderKind::TeamsOrg => OnboardingMode::TeamsOrg,
        OnboardingProviderKind::TeamsPersonal => OnboardingMode::TeamsPersonal,
        OnboardingProviderKind::GoogleWorkspace => OnboardingMode::GoogleCalendar,
        OnboardingProviderKind::AppleIcloud => OnboardingMode::AppleIcloud,
        OnboardingProviderKind::Nextcloud => OnboardingMode::Nextcloud,
        OnboardingProviderKind::CustomCaldav => OnboardingMode::CustomCaldav,
        OnboardingProviderKind::Ics => OnboardingMode::IcsFeed,
        OnboardingProviderKind::Slack => OnboardingMode::SlackChat,
        OnboardingProviderKind::Matrix => OnboardingMode::MatrixChat,
        OnboardingProviderKind::NextcloudTalk => OnboardingMode::TalkChat,
        OnboardingProviderKind::SipVoip => OnboardingMode::SipAccount,
        OnboardingProviderKind::Imap => OnboardingMode::ImapMail,
        OnboardingProviderKind::CardDav => OnboardingMode::CardDavContacts,
        OnboardingProviderKind::IpcPlugin => OnboardingMode::ChatPlugin,
    }
}

fn settings_area_button_id(area: SettingsArea) -> &'static str {
    match area {
        SettingsArea::Accounts => "settings-area-accounts",
        SettingsArea::Devices => "settings-area-devices",
        SettingsArea::Notifications => "settings-area-notifications",
        SettingsArea::Startup => "settings-area-startup",
        SettingsArea::Sync => "settings-area-sync",
        SettingsArea::NewsFeeds => "settings-area-news-feeds",
        SettingsArea::Hub => "settings-area-hub",
        SettingsArea::Babelfish => "settings-area-babelfish",
        SettingsArea::Transcription => "settings-area-transcription",
        SettingsArea::HubBackup => "settings-area-backup",
    }
}

impl XbabelHubView {
    fn render_settings_area_entry<V>(
        &self,
        entry: SettingsAreaEntry,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<V>
    where
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    {
        let obsidian = surface::settings_obsidian_surface();
        let mut body = surface::settings_body();
        body.size_px = self.step_size(surface::ShellStep::Body);
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        let id = settings_area_button_id(entry.area);
        let icon = entry.area.icon();
        let subtitle = entry.subtitle.clone();
        let badge = entry.count_badge.clone();
        let hover_bg = Self::settings_rgba(surface::ObsidianElevation::Hover.color());
        let active_text = Self::settings_rgba(surface::ObsidianAccent::Champagne.color());
        let text_secondary = Self::settings_rgba(surface::ObsidianText::Secondary.color());
        let text_primary = Self::settings_rgba(surface::ObsidianText::Primary.color());
        div()
            .id(id)
            .relative()
            .px(px(10.))
            .py(px(7.))
            .gap_0p5()
            .rounded(px(6.))
            .cursor_pointer()
            .when(active, |row| {
                row.bg(Self::settings_rgba(obsidian.active_tint))
            })
            .when(!active, |row| {
                row.hover(move |s| s.bg(hover_bg).text_color(text_primary))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .when(active, |row| {
                row.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(7.))
                        .bottom(px(7.))
                        .w(px(2.))
                        .rounded_full()
                        .bg(active_text),
                )
            })
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        svg()
                            .path(icon.asset_path())
                            .size(px(15.))
                            .mt(px(2.))
                            .flex_none()
                            .text_color(if active { active_text } else { text_secondary }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_family(body.family)
                                            .font_weight(if active {
                                                FontWeight::MEDIUM
                                            } else {
                                                FontWeight(f32::from(body.weight))
                                            })
                                            .text_size(px(13.))
                                            .text_color(if active {
                                                active_text
                                            } else {
                                                text_secondary
                                            })
                                            .child(entry.name),
                                    )
                                    .when_some(badge, |row, badge| {
                                        row.child(
                                            div()
                                                .font_family(meta.family)
                                                .font_weight(FontWeight(f32::from(meta.weight)))
                                                .text_size(px(f32::from(meta.size_px)))
                                                .text_color(Self::settings_rgba(meta.color))
                                                .child(badge),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .font_family(meta.family)
                                    .font_weight(FontWeight(f32::from(meta.weight)))
                                    .text_size(px(f32::from(meta.size_px)))
                                    .text_color(Self::settings_rgba(meta.color))
                                    .child(subtitle),
                            ),
                    ),
            )
    }
    /// One sync: the calendar fetch and the mail fetch run side by side in the background.
    /// The Hub applies each result when it lands and counts the sync as running until both
    /// have landed.
    pub(crate) fn trigger_sync(&mut self, cx: &mut Context<Self>) {
        let Some(start) = self.hub.begin_hub_sync(Utc::now().timestamp()) else {
            return;
        };
        self.hub.refresh_teams_graph_tokens();
        let now_secs = start.now_epoch_secs;
        let calendar_sources = start.calendar_sources;
        let address_book_sources = start.address_book_sources;
        let mail_sources = start.mail_sources;
        let invitation_scans = start.invitation_scans;

        cx.spawn(async move |this, cx| {
            let (fetched, invitations) = cx
                .background_executor()
                .spawn(async move {
                    let secrets = OsKeyringSecretStore;
                    let fetched = xbabel_mail::fetch_person_mail(
                        &address_book_sources,
                        &mail_sources,
                        &secrets,
                        now_secs,
                        None,
                        None,
                    );
                    // New Invitations go into their InvitationCalendar on the same job.
                    let invitations = xbabel_mail::run_invitation_scans(
                        &invitation_scans,
                        &secrets,
                        now_secs,
                        None,
                    );
                    (fetched, invitations)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if let Some(notice) = view.hub.apply_mail_sync(fetched, now_secs) {
                    view.onboarding_status = Some(onboarding_notice(notice, false));
                }
                // After the mail result: its errors stay on the mail-source row.
                view.hub.apply_invitation_scans(invitations);
                cx.notify();
            });
        })
        .detach();

        self.spawn_calendar_fetch(calendar_sources, now_secs, cx, move |hub, fetched| {
            let _ = hub.apply_calendar_sync(fetched, now_secs);
        });
    }

    /// After a token renewal: fetches the due Outlook **CalendarSource**s again in the
    /// background and hands the result to the Hub.
    pub(crate) fn start_calendar_refetch(&mut self, cx: &mut Context<Self>) {
        let Some(refetch) = self.hub.take_calendar_refetch() else {
            return;
        };
        let sources = refetch.sources.clone();
        let now_secs = Utc::now().timestamp();
        self.spawn_calendar_fetch(sources, now_secs, cx, move |hub, fetched| {
            let _ = hub.apply_calendar_refetch(refetch, fetched);
        });
    }

    /// Fetches `sources` on the background executor (with its own keyring) and hands the
    /// result to `apply` on the Hub. Reminders and the window follow the landed result.
    fn spawn_calendar_fetch(
        &mut self,
        sources: Vec<CalendarSourceConfig>,
        now_secs: i64,
        cx: &mut Context<Self>,
        apply: impl FnOnce(&mut HubController, FetchedCalendar) + 'static,
    ) {
        cx.spawn(async move |this, cx| {
            let fetched = cx
                .background_executor()
                .spawn(async move {
                    let secrets = OsKeyringSecretStore;
                    fetch_all_enabled_sources(&sources, &secrets, now_secs)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                apply(&mut view.hub, fetched);
                view.poll_and_notify_reminders(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn sync_page(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let minutes = self.hub.hub_sync_interval_minutes();
        let interval_label = self.hub.settings_field_label(SettingsField::SyncInterval);
        let zone_label = self.hub.settings_field_label(SettingsField::TimeZone);
        let choices = [5_u16, 15, 60]
            .into_iter()
            .map(|choice| (choice.to_string(), choice == minutes, choice))
            .collect();
        v_flex()
            .p_4()
            .rounded_lg()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(self.sync_interval_row(
                "sync-interval",
                interval_label,
                identified == Some(SettingsField::SyncInterval),
                choices,
                cx,
            ))
            .child(
                v_flex()
                    .id("sync-time-zone")
                    .gap_2()
                    .child(
                        div()
                            .when(
                                identified == Some(SettingsField::TimeZone),
                                Self::tint_identified,
                            )
                            .font_family(surface::settings_meta().family)
                            .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                            .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                            .text_color(Self::settings_rgba(surface::settings_meta().color))
                            .child(zone_label),
                    )
                    .child(Input::new(&self.sync_time_zone_input)),
            )
    }

    fn sync_interval_row(
        &self,
        id: &'static str,
        label: String,
        marked: bool,
        choices: Vec<(String, bool, u16)>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        v_flex()
            .id(id)
            .gap_2()
            .child(
                div()
                    .when(marked, Self::tint_identified)
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(label),
            )
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .children(choices.into_iter().enumerate().map(
                        |(index, (choice_label, active, minutes))| {
                            self.settings_choice_button(
                                (id, index),
                                choice_label,
                                active,
                                move |this, _, _| {
                                    let written = this.hub.set_hub_sync_interval_minutes(minutes);
                                    this.show_write(written);
                                },
                                cx,
                            )
                        },
                    )),
            )
    }
}

/// The next colour of a **Calendar** source swatch, wrapping round.
fn next_swatch(current: &str) -> &'static str {
    let pos = COLOR_SWATCHES
        .iter()
        .position(|c| c.eq_ignore_ascii_case(current.trim()))
        .unwrap_or(0);
    COLOR_SWATCHES[(pos + 1) % COLOR_SWATCHES.len()]
}
