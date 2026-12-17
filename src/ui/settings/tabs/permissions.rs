// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSButton, NSFont, NSTextField, NSView};
use objc2_foundation::NSString;

use super::permission_card::{permission_card, show_status};
use crate::config::Config;
use crate::i18n::{Key, t};
use crate::macos::system_settings::{self, PrivacyPane};
use crate::macos::{capture, permissions, relaunch};
use crate::ui::settings::widgets::{button, label, note, two_columns, vstack};

const SECTION_SPACING: f64 = 16.0;

/// The labels that change while the tab is shown.
struct StatusLabels {
    accessibility: Retained<NSTextField>,
    screen_recording: Retained<NSTextField>,
    summary: Retained<NSTextField>,
}

thread_local! {
    static STATUS: RefCell<Option<StatusLabels>> = const { RefCell::new(None) };
}

pub fn build(mtm: MainThreadMarker, _config: &Config) -> Retained<NSView> {
    let intro = note(mtm, t(Key::PermissionsIntro));
    let (accessibility_card, accessibility) = accessibility_card(mtm);
    let (screen_card, screen_recording) = screen_recording_card(mtm);
    let cards = two_columns(mtm, &[&accessibility_card], &[&screen_card]);
    match_heights(&accessibility_card, &screen_card);
    let summary = label(mtm, "");
    summary.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    let views: [&NSView; 3] = [&intro, &cards, &summary];
    let content = vstack(mtm, &views, SECTION_SPACING);
    STATUS.set(Some(StatusLabels { accessibility, screen_recording, summary }));
    refresh_status();
    Retained::into_super(content)
}

/// Shows the current permission state; called every second while the settings window is open.
pub fn refresh_status() {
    STATUS.with_borrow(|status| {
        let Some(status) = status else { return };
        let trusted = permissions::is_trusted();
        show_status(&status.accessibility, trusted);
        show_status(&status.screen_recording, capture::has_permission());
        let summary = if trusted { Key::PermissionsReady } else { Key::PermissionsWaiting };
        status.summary.setStringValue(&NSString::from_str(t(summary)));
    });
}

/// The two cards sit side by side; the shorter one grows to the taller one's height.
fn match_heights(first: &NSView, second: &NSView) {
    first.heightAnchor().constraintEqualToAnchor(&second.heightAnchor()).setActive(true);
}

fn accessibility_card(mtm: MainThreadMarker) -> (Retained<NSView>, Retained<NSTextField>) {
    let open = button(mtm, t(Key::OpenSystemSettings), || {
        permissions::request();
        system_settings::open(PrivacyPane::Accessibility);
    });
    permission_card(mtm, Key::AccessibilityTitle, Key::AccessibilityText, &[&open])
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
