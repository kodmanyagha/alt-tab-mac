// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSButton, NSFont, NSTextField, NSView};
use objc2_foundation::NSString;

use super::permission_card::{permission_card, show_problem, show_status};
use crate::config::Config;
use crate::core::accessibility::AccessibilityState;
use crate::i18n::{Key, t};
use crate::macos::system_settings::{self, PrivacyPane};
use crate::macos::{capture, permissions, relaunch};
use crate::ui::settings::widgets::{button, label, match_heights, note, two_columns, vstack};

const SECTION_SPACING: f64 = 16.0;

/// The labels that change while the tab is shown.
struct StatusLabels {
    accessibility: Retained<NSTextField>,
    reset: Retained<NSButton>,
    screen_recording: Retained<NSTextField>,
    summary: Retained<NSTextField>,
}

thread_local! {
    static STATUS: RefCell<Option<StatusLabels>> = const { RefCell::new(None) };
}

pub fn build(mtm: MainThreadMarker, _config: &Config) -> Retained<NSView> {
    let intro = note(mtm, t(Key::PermissionsIntro));
    let (accessibility_card, accessibility, reset) = accessibility_card(mtm);
    let (screen_card, screen_recording) = screen_recording_card(mtm);
    let cards = two_columns(mtm, &[&accessibility_card], &[&screen_card]);
    match_heights(&accessibility_card, &screen_card);
    let summary = label(mtm, "");
    summary.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    let views: [&NSView; 3] = [&intro, &cards, &summary];
    let content = vstack(mtm, &views, SECTION_SPACING);
    STATUS.set(Some(StatusLabels { accessibility, reset, screen_recording, summary }));
    refresh_status();
    Retained::into_super(content)
}

/// Shows the current permission state; called every second while the settings window is open.
pub fn refresh_status() {
    STATUS.with_borrow(|status| {
        let Some(status) = status else { return };
        let state = permissions::state();
        let (problem, summary) = texts_for(state);
        show_problem(&status.accessibility, problem);
        status.reset.setHidden(state != AccessibilityState::LostAfterUpdate);
        show_status(&status.screen_recording, capture::has_permission());
        status.summary.setStringValue(&NSString::from_str(t(summary)));
    });
}

/// The Accessibility status line (`None` when granted) and the summary below the cards.
fn texts_for(state: AccessibilityState) -> (Option<Key>, Key) {
    match state {
        AccessibilityState::Granted => (None, Key::PermissionsReady),
        AccessibilityState::Missing => (Some(Key::PermissionMissing), Key::PermissionsWaiting),
        AccessibilityState::LostAfterUpdate => (Some(Key::PermissionLostAfterUpdate), Key::PermissionsLostAfterUpdate),
    }
}

fn accessibility_card(mtm: MainThreadMarker) -> (Retained<NSView>, Retained<NSTextField>, Retained<NSButton>) {
    let open = button(mtm, t(Key::OpenSystemSettings), open_accessibility_settings);
    let reset = button(mtm, t(Key::ResetPermission), || {
        if permissions::reset() {
            open_accessibility_settings();
        }
    });
    reset.setHidden(true);
    let buttons: [&NSButton; 2] = [&open, &reset];
    let (card, status) = permission_card(mtm, Key::AccessibilityTitle, Key::AccessibilityText, &buttons);
    (card, status, reset)
}

/// The system prompt adds the app to the list (switched off), then System Settings opens on that list.
fn open_accessibility_settings() {
    permissions::request();
    system_settings::open(PrivacyPane::Accessibility);
}

fn screen_recording_card(mtm: MainThreadMarker) -> (Retained<NSView>, Retained<NSTextField>) {
    let open = button(mtm, t(Key::OpenSystemSettings), || {
        capture::request_permission();
        system_settings::open(PrivacyPane::ScreenRecording);
    });
    let restart = button(mtm, t(Key::RestartApp), move || restart_app(mtm));
    let buttons: [&NSButton; 2] = [&open, &restart];
    permission_card(mtm, Key::ScreenRecordingTitle, Key::ScreenRecordingText, &buttons)
}

/// Screen Recording only takes effect after a restart.
fn restart_app(mtm: MainThreadMarker) {
    match relaunch::schedule_reopen() {
        Ok(()) => NSApplication::sharedApplication(mtm).terminate(None),
        Err(error) => tracing::error!(%error, "could not restart the app"),
    }
}
