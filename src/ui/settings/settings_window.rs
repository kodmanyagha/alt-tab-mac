// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::{Cell, RefCell};
use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSTabView, NSWindow};
use objc2_foundation::NSString;

use super::binding;
use super::tabs::{TABS, permissions_tab_index, refresh_permission_status};
use super::window::{make_window, padded};
use crate::i18n::{Key, t};

const STATUS_REFRESH_INTERVAL: Duration = Duration::from_secs(1);

struct SettingsWindow {
    window: Retained<NSWindow>,
    tabs: Retained<NSTabView>,
}

thread_local! {
    static SETTINGS: RefCell<Option<SettingsWindow>> = const { RefCell::new(None) };
    static REFRESHING: Cell<bool> = const { Cell::new(false) };
}

/// Opens the settings window (brings it to the front if already open).
pub fn open(mtm: MainThreadMarker) {
    ensure_window(mtm);
    rebuild_now(mtm);
    focus(mtm);
}

/// Opens the settings window on the Permissions tab (first launch without Accessibility, menu → Permissions…).
pub fn open_permissions(mtm: MainThreadMarker) {
    open(mtm);
    SETTINGS.with_borrow(|s| {
        if let Some(s) = s {
            s.tabs.selectTabViewItemAtIndex(permissions_tab_index() as isize);
        }
    });
}

/// Brings the window to the front without rebuilding its content.
pub fn focus(mtm: MainThreadMarker) {
    let shown = with_window(|w| {
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        w.makeKeyAndOrderFront(None);
        crate::ui::own_window::track(mtm, w);
    });
    match shown {
        Some(()) => start_refreshing_status(),
        None => open(mtm),
    }
}

/// Access to the settings window if it has been created.
fn with_window<R>(f: impl FnOnce(&NSWindow) -> R) -> Option<R> {
    SETTINGS.with_borrow(|s| s.as_ref().map(|s| f(&s.window)))
}

/// Rebuilds the tabs with the current settings. Deferred to the next run loop turn so it can be called from inside a
/// control's action.
pub fn rebuild() {
    DispatchQueue::main().exec_async(|| {
        if let Some(mtm) = MainThreadMarker::new() {
            rebuild_now(mtm);
        }
    });
}

fn ensure_window(mtm: MainThreadMarker) {
    SETTINGS.with_borrow_mut(|s| {
        if s.is_none() {
            let (window, tabs) = make_window(mtm);
            *s = Some(SettingsWindow { window, tabs });
        }
    });
}

fn rebuild_now(mtm: MainThreadMarker) {
    SETTINGS.with_borrow(|s| {
        if let Some(s) = s {
            s.window.setTitle(&NSString::from_str(t(Key::SettingsTitle)));
            rebuild_into(mtm, &s.tabs);
        }
    });
}

/// Builds the tab contents from scratch with the current settings.
pub fn rebuild_into(mtm: MainThreadMarker, tabs: &NSTabView) {
    binding::reset();
    let config = crate::controller::current_config();
    for (index, tab) in TABS.iter().enumerate() {
        let content = (tab.build)(mtm, &config);
        let item = tabs.tabViewItemAtIndex(index as isize);
        item.setLabel(&NSString::from_str(t(tab.title)));
        item.setView(Some(&padded(mtm, &content)));
    }
}

/// Keeps the permission status on the Permissions tab live. Only one refresh loop runs, however often the window is
/// opened; it stops when the window closes.
fn start_refreshing_status() {
    if !REFRESHING.replace(true) {
        schedule_status_refresh();
    }
}

fn schedule_status_refresh() {
    let when = DispatchTime::try_from(STATUS_REFRESH_INTERVAL).unwrap_or(DispatchTime::NOW);
    let _ = DispatchQueue::main().after(when, || {
        if with_window(|w| w.isVisible()).unwrap_or(false) {
            refresh_permission_status();
            schedule_status_refresh();
        } else {
            REFRESHING.set(false);
        }
    });
}
