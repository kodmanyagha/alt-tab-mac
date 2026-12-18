// SPDX-License-Identifier: GPL-3.0-or-later

use super::geometry::Rect;
use super::window_kind::WindowKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(pub u32);

/// The list items of apps without windows have IDs with this bit set. The window server numbers windows upwards from 1
/// and never gets near it.
const APP_WITHOUT_WINDOWS_FLAG: u32 = 1 << 31;

impl WindowId {
    /// The list item of the app with this pid when it has no windows.
    pub fn of_app_without_windows(pid: Pid) -> Self {
        Self(APP_WITHOUT_WINDOWS_FLAG | pid.0 as u32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpaceId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pid(pub i32);

#[derive(Clone, Debug, PartialEq)]
pub struct WindowInfo {
    pub id: WindowId,
    pub pid: Pid,
    pub app_name: String,
    pub bundle_id: String,
    pub title: String,
    pub frame: Rect,
    pub is_minimized: bool,
    pub is_app_hidden: bool,
    pub is_on_active_space: bool,
    pub kind: WindowKind,
}

impl WindowInfo {
    pub fn is_app_without_windows(&self) -> bool {
        self.kind == WindowKind::AppWithoutWindows
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScreenInfo {
    pub frame: Rect,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub windows: Vec<WindowInfo>,
    pub frontmost_pid: Option<Pid>,
    pub focused_window: Option<WindowId>,
    pub screens: Vec<Rect>,
    pub screen_names: Vec<String>,
}

impl Snapshot {
    pub fn window(&self, id: WindowId) -> Option<&WindowInfo> {
        self.windows.iter().find(|w| w.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_item_id_never_matches_a_window_id() {
        let id = WindowId::of_app_without_windows(Pid(512));
        assert_ne!(id, WindowId(512), "the app item of pid 512 must not collide with window 512");
        assert_eq!(id, WindowId::of_app_without_windows(Pid(512)), "the same app always gets the same item ID");
    }
}
