//! Non-blocking startup, 30-minute periodic, and manual **NewsFeed** sync loop for `XbabelHubView`.

use crate::XbabelHubView;
use crate::controller::fetch_news_feed_jobs;
use chrono::Utc;
use gpui_kit::Context;
use std::time::Duration as StdDuration;

/// Periodic background **NewsFeed** refresh interval (30 minutes).
pub(crate) const NEWS_FEED_SYNC_INTERVAL_SECS: u64 = 30 * 60;

impl XbabelHubView {
    /// Starts the startup **NewsFeed** sync and the 30-minute background refresh loop.
    pub(crate) fn start_news_feed_sync_loops(&mut self, cx: &mut Context<Self>) {
        self.trigger_news_feed_sync(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(StdDuration::from_secs(NEWS_FEED_SYNC_INTERVAL_SECS))
                    .await;
                let keep_going = this
                    .update(cx, |view, cx| {
                        view.trigger_news_feed_sync(cx);
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    /// Triggers a manual **NewsFeed** sync if **Today** or **Settings** requested one.
    pub(crate) fn poll_manual_news_feed_refresh(&mut self, cx: &mut Context<Self>) {
        if self.hub.news_feed_refresh_pending() {
            self.trigger_news_feed_sync(cx);
        }
    }

    /// Runs enabled **NewsFeed** fetches on the background executor and notifies GPUI on completion.
    pub(crate) fn trigger_news_feed_sync(&mut self, cx: &mut Context<Self>) {
        let Some(jobs) = self.hub.begin_news_feed_sync() else {
            return;
        };
        let now_epoch_secs = Utc::now().timestamp();
        let fetch_task = cx
            .background_executor()
            .spawn(async move { fetch_news_feed_jobs(jobs, now_epoch_secs) });
        cx.spawn(async move |this, cx| {
            let outcomes = fetch_task.await;
            let _ = this.update(cx, |view, cx| {
                if view.hub.finish_news_feed_sync(outcomes) {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
