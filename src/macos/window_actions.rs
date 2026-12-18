// SPDX-License-Identifier: GPL-3.0-or-later

use objc2_app_kit::NSRunningApplication;

use super::ax::AxElement;
use crate::core::actions::WindowAction;
use crate::core::model::Pid;

pub fn perform(action: WindowAction, pid: Pid, window: &AxElement, app: &AxElement) {
    let ok = match action {
        WindowAction::Close => window.close(),
        WindowAction::Minimize => window.set_minimized(true),
        WindowAction::HideApp => app.set_hidden(true),
        WindowAction::QuitApp => quit(pid),
    };
    if !ok {
        tracing::warn!(action = ?action, pid = pid.0, "window action failed");
    }
}

/// Actions on the list item of an app without windows. Closing and minimizing have no window to act on.
pub fn perform_on_app(action: WindowAction, pid: Pid) {
    let ok = match action {
        WindowAction::HideApp => hide(pid),
        WindowAction::QuitApp => quit(pid),
        WindowAction::Close | WindowAction::Minimize => true,
    };
    if !ok {
        tracing::warn!(action = ?action, pid = pid.0, "app action failed");
    }
}

fn hide(pid: Pid) -> bool {
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid.0).is_some_and(|app| app.hide())
}

fn quit(pid: Pid) -> bool {
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid.0).is_some_and(|app| app.terminate())
}
