// SPDX-License-Identifier: GPL-3.0-or-later

//! List items for running Dock apps that have no windows (Mail or Safari after their last window was closed), so they
//! stay reachable when the system ⌘Tab is taken over.

use std::collections::HashSet;

use crate::core::geometry::Rect;
use crate::core::model::{Pid, WindowId, WindowInfo};
use crate::core::window_kind::WindowKind;

use super::state::{TrackedApp, Tracker};

impl Tracker {
    /// One item for every Dock app with no listed window.
    pub fn apps_without_windows(&self) -> Vec<WindowInfo> {
        let with_windows = self.pids_with_windows();
        self.apps
            .iter()
            .filter(|(pid, app)| app.is_dock_app && !with_windows.contains(pid))
            .map(|(&pid, app)| app_item(pid, app))
            .collect()
    }

    /// When an app without windows comes to the front, its item becomes the focused one, so the switcher starts on
    /// the item after it.
    pub fn focus_app_without_windows(&mut self, pid: Pid) {
        let has_no_windows = !self.pids_with_windows().contains(&pid);
        match self.apps.get(&pid) {
            Some(app) if app.is_dock_app && has_no_windows => self.touch(WindowId::of_app_without_windows(pid)),
            _ => self.focused = None,
        }
    }

    fn pids_with_windows(&self) -> HashSet<Pid> {
        self.windows.values().filter(|w| !w.is_orphan).map(|w| w.info.pid).collect()
    }
}

fn app_item(pid: Pid, app: &TrackedApp) -> WindowInfo {
    WindowInfo {
        id: WindowId::of_app_without_windows(pid),
        pid,
        app_name: app.name.clone(),
        bundle_id: app.bundle_id.clone(),
        title: String::new(),
        frame: Rect::default(),
        is_minimized: false,
        is_app_hidden: app.is_hidden,
        is_on_active_space: false,
        kind: WindowKind::AppWithoutWindows,
    }
}
