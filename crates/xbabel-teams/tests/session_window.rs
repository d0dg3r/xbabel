//! The open window of a Teams **Session** comes to the front instead of starting again (spec
//! `hub-upstream-ui-ports`, ticket 01).

#[path = "support/stand_in_browser.rs"]
mod stand_in;

use std::sync::{Arc, Mutex};

use serde_json::json;
use stand_in::stand_in_browser;
use xbabel_teams::session::{DevToolsPageReader, TeamsSessionPageReader};

#[test]
fn the_page_reader_brings_the_teams_page_to_the_front() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let methods = Arc::clone(&seen);
    let devtools = stand_in_browser(move |method, _| {
        methods.lock().expect("seen").push(method.to_string());
        json!({})
    });

    DevToolsPageReader
        .bring_to_front(devtools)
        .expect("in front");

    assert_eq!(*seen.lock().expect("seen"), vec!["Page.bringToFront"]);
}
