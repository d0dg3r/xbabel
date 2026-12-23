//! The Teams Engine's `session::Transport` over Chromium's DevTools pipe (audit B1). Each
//! tab is a flattened target session on the one pipe the **Hub** holds; the engine's own
//! `TabChannel` carries its commands and events, so no DevTools port is ever opened.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use session::{
    App, BoxFuture, Diagnosis, Error, OpenedTab, Result, TabChannel, TabEvent, Target, Transport,
    find_app_tab, has_login_tab,
};
use xbabel_core::cdp_pipe::{self, CdpPipe, DevtoolsId};

/// How long attaching to a page may take before the tab counts as unreachable.
const ATTACH_TIMEOUT: Duration = Duration::from_secs(15);

/// How often a pump whose commands are done looks whether its events are still read.
const EVENTS_POLL: Duration = Duration::from_millis(500);

/// Reaches the Teams web app in the Chromium behind `devtools`.
pub struct PipeTransport {
    devtools: DevtoolsId,
}

impl PipeTransport {
    pub fn new(devtools: DevtoolsId) -> Self {
        Self { devtools }
    }

    fn pipe(&self) -> Result<Arc<CdpPipe>> {
        cdp_pipe::lookup(self.devtools)
            .ok_or_else(|| self.no_browser("DevTools-Pipe nicht verbunden"))
    }

    fn no_browser(&self, reason: &str) -> Error {
        Error::NoBrowser {
            endpoint: format!("DevTools-Pipe {}", self.devtools),
            reason: reason.to_string(),
        }
    }

    /// The browser's page targets in the engine's shape; the id travels in the url field
    /// the engine reads as the tab's address.
    async fn targets(&self) -> Result<Vec<(String, Target)>> {
        let devtools = self.devtools;
        let pages =
            tokio::task::spawn_blocking(move || xbabel_core::cdp::query_page_targets(devtools))
                .await
                .map_err(|error| self.no_browser(&error.to_string()))?
                .map_err(|error| self.no_browser(&error.to_string()))?;
        pages
            .into_iter()
            .map(|page| {
                let target = serde_json::from_value(json!({
                    "type": page.target_type,
                    "url": page.url,
                    "webSocketDebuggerUrl": page.web_socket_debugger_url,
                }))
                .map_err(|error| Error::Cdp(error.to_string()))?;
                Ok((page.id, target))
            })
            .collect()
    }

    /// The page id and target of `app`'s tab, if the browser has one.
    async fn app_tab(&self, app: App) -> Result<Option<(String, Target)>> {
        let targets = self.targets().await?;
        let only: Vec<Target> = targets.iter().map(|(_, target)| target.clone()).collect();
        let Some(found) = find_app_tab(&only, app) else {
            return Ok(None);
        };
        let index = only
            .iter()
            .position(|target| std::ptr::eq(target, found))
            .unwrap_or_default();
        Ok(targets.into_iter().nth(index))
    }
}

/// Opens page `target_id` as an engine tab: commands go over the pipe on its own session,
/// and with `with_events` the page's events come back. The session is detached once every
/// `TabControl` and the events are dropped.
pub async fn open_tab(pipe: Arc<CdpPipe>, target_id: &str, with_events: bool) -> Result<OpenedTab> {
    let attaching = pipe.clone();
    let target = target_id.to_string();
    let session = tokio::task::spawn_blocking(move || attaching.attach(&target, ATTACH_TIMEOUT))
        .await
        .map_err(|error| Error::Cdp(error.to_string()))?
        .map_err(|error| Error::Cdp(error.to_string()))?;

    let TabChannel {
        control,
        events,
        mut commands,
        event_sink,
    } = TabChannel::new(with_events);
    let watched = event_sink.as_ref().map(|sink| sink.downgrade());
    if let Some(sink) = event_sink {
        pipe.subscribe(
            &session,
            Box::new(move |method: &str, params: &Value| {
                sink.send(TabEvent {
                    method: method.to_string(),
                    params: params.clone(),
                })
                .is_ok()
            }),
        );
    }

    tokio::spawn(async move {
        while let Some(command) = commands.recv().await {
            let method = command.method.clone();
            let params = command.params.clone();
            pipe.send(
                Some(&session),
                &method,
                params,
                Box::new(move |answer| command.respond(answer.map_err(Error::Cdp))),
            );
        }
        // The events outlive the controls until their reader lets go or the browser goes.
        if let Some(watched) = watched {
            loop {
                match watched.upgrade() {
                    Some(sink) if !sink.is_closed() && !pipe.is_closed() => {}
                    _ => break,
                }
                tokio::time::sleep(EVENTS_POLL).await;
            }
        }
        pipe.detach(&session);
    });

    Ok((control, events))
}

impl Transport for PipeTransport {
    fn check(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move { self.targets().await.map(drop) })
    }

    fn open(&self, app: App, with_events: bool) -> BoxFuture<'_, Result<Option<OpenedTab>>> {
        Box::pin(async move {
            let Some((id, _)) = self.app_tab(app).await? else {
                return Ok(None);
            };
            open_tab(self.pipe()?, &id, with_events).await.map(Some)
        })
    }

    fn wake(&self, app: App) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            let Some((id, target)) = self.app_tab(app).await? else {
                return Ok(());
            };
            let (control, _) = open_tab(self.pipe()?, &id, false).await?;
            if app.is_park_url(&target.url) {
                control
                    .call(
                        "Page.navigate",
                        json!({"url": app.start_url_like(&target.url)}),
                    )
                    .await?;
            } else {
                control
                    .call("Page.reload", json!({"ignoreCache": false}))
                    .await?;
            }
            Ok(())
        })
    }

    fn diagnose(&self, apps: &'static [App]) -> BoxFuture<'_, Result<Diagnosis>> {
        Box::pin(async move {
            let targets: Vec<Target> = self
                .targets()
                .await?
                .into_iter()
                .map(|(_, target)| target)
                .collect();
            Ok(Diagnosis {
                login_pending: has_login_tab(&targets),
                app_tab_open: apps
                    .iter()
                    .any(|&app| find_app_tab(&targets, app).is_some()),
            })
        })
    }
}
