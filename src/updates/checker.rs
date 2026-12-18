// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional update check. Runs once a day when turned on in the settings, or when the user clicks "Check now". The
//! result is kept on the main thread and shown in the menu bar menu and on the General tab.

use std::cell::Cell;
use std::thread;
use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::MainThreadMarker;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

use super::latest_release::{RELEASES_URL, fetch_latest_version};
use crate::core::version::Version;

const FIRST_CHECK_DELAY: Duration = Duration::from_secs(30);
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    UpToDate,
    Available(Version),
    Failed,
}

thread_local! {
    static LAST_STATUS: Cell<Option<UpdateStatus>> = const { Cell::new(None) };
    static CHECKING: Cell<bool> = const { Cell::new(false) };
}

/// The result of the last check; `None` before the first one.
pub fn last_status() -> Option<UpdateStatus> {
    LAST_STATUS.get()
}

pub fn available_update() -> Option<Version> {
    match last_status() {
        Some(UpdateStatus::Available(version)) => Some(version),
        _ => None,
    }
}

/// Whether a check is running; the settings show a spinner and disable "Check now" meanwhile.
pub fn is_checking() -> bool {
    CHECKING.get()
}

/// Checks shortly after launch and then once a day, whenever the setting is on at that moment.
pub fn start_automatic_checks() {
    schedule_automatic_check(FIRST_CHECK_DELAY);
}

fn schedule_automatic_check(delay: Duration) {
    let Ok(when) = DispatchTime::try_from(delay) else { return };
    let _ = DispatchQueue::main().after(when, || {
        if crate::controller::current_config().general.check_for_updates {
            check_now();
        }
        schedule_automatic_check(CHECK_INTERVAL);
    });
}

/// Starts a check in the background; the menu and the settings are updated when it finishes. Main thread only.
pub fn check_now() {
    if CHECKING.replace(true) {
        return;
    }
    let spawned = thread::Builder::new().name("update-check".into()).spawn(|| {
        let status = status_for(fetch_latest_version());
        DispatchQueue::main().exec_async(move || finish(status));
    });
    if let Err(error) = spawned {
        tracing::error!(%error, "could not start the update check");
        CHECKING.set(false);
    }
    crate::ui::settings::rebuild();
}

fn status_for(latest: Option<Version>) -> UpdateStatus {
    let current: Option<Version> = env!("CARGO_PKG_VERSION").parse().ok();
    match (latest, current) {
        (Some(latest), Some(current)) if latest > current => UpdateStatus::Available(latest),
        (Some(_), Some(_)) => UpdateStatus::UpToDate,
        _ => UpdateStatus::Failed,
    }
}

fn finish(status: UpdateStatus) {
    CHECKING.set(false);
    LAST_STATUS.set(Some(status));
    tracing::info!(?status, "update check finished");
    if let Some(mtm) = MainThreadMarker::new() {
        crate::ui::status_item::rebuild_menu(mtm);
    }
    crate::ui::settings::rebuild();
}

pub fn open_download_page() {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(RELEASES_URL)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}
