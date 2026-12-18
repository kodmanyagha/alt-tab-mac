// SPDX-License-Identifier: GPL-3.0-or-later

use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};

use crate::core::model::Pid;

/// Brings a running app to the front as a click on its Dock icon does: opening the bundle of a running app sends it a
/// "reopen" event, so an app without windows opens its main window (Mail its viewer, Safari a new window). Plain
/// activation would only switch the menu bar. Apps without a bundle are activated.
pub fn reopen_app(pid: Pid) -> bool {
    let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid.0) else {
        return false;
    };
    let reopened = app.bundleURL().is_some_and(|url| NSWorkspace::sharedWorkspace().openURL(&url));
    #[allow(deprecated)]
    let activated = || app.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps);
    reopened || activated()
}
