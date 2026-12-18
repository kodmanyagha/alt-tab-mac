// SPDX-License-Identifier: GPL-3.0-or-later

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSButton, NSColor, NSFont, NSTextField, NSView};
use objc2_foundation::NSString;

use crate::i18n::{Key, t};
use crate::ui::settings::widgets::{fieldset, hstack, label, note};

/// A titled box that explains one permission, shows whether it is granted and offers buttons to grant it.
pub fn permission_card(
    mtm: MainThreadMarker,
    title: Key,
    text: Key,
    buttons: &[&NSButton],
) -> (Retained<NSView>, Retained<NSTextField>) {
    let description = note(mtm, t(text));
    let status = label(mtm, "");
    status.setFont(Some(&NSFont::boldSystemFontOfSize(12.0)));
    let button_views: Vec<&NSView> = buttons.iter().map(|button| -> &NSView { button }).collect();
    let button_row = hstack(mtm, &button_views);
    let card = fieldset(mtm, t(title), &[&description, &status, &button_row]);
    (card, status)
}

/// Shows "Granted" in green or "Not granted" in orange.
pub fn show_status(status: &NSTextField, granted: bool) {
    show_problem(status, if granted { None } else { Some(Key::PermissionMissing) });
}

/// Shows "Granted" in green, or the problem in orange.
pub fn show_problem(status: &NSTextField, problem: Option<Key>) {
    let (text, color) = match problem {
        None => (t(Key::PermissionGranted), NSColor::systemGreenColor()),
        Some(problem) => (t(problem), NSColor::systemOrangeColor()),
    };
    status.setStringValue(&NSString::from_str(text));
    status.setTextColor(Some(&color));
}
