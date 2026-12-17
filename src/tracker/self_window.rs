// SPDX-License-Identifier: GPL-3.0-or-later

use crate::core::model::{Pid, WindowId, WindowInfo};
use crate::core::spaces::space_state;
use crate::macos::spaces;

use super::state::Tracker;

pub fn is_self(pid: Pid) -> bool {
    pid.0 as u32 == std::process::id()
}

impl Tracker {
    /// One of our own windows (the settings window) was opened or brought to the front.
    pub fn show_self_window(&mut self, window: WindowInfo) {
        self.touch(window.id);
        self.self_windows.retain(|known| known.id != window.id);
        self.self_windows.push(window);
        self.refresh_self_window_spaces();
    }

    pub fn close_self_window(&mut self, id: WindowId) {
        self.self_windows.retain(|known| known.id != id);
        self.mru.remove(id);
    }

    /// When our app comes to the front, the focus is on the most recently used of our windows.
    pub fn activate_self(&mut self) -> bool {
        let Some(id) = self.self_windows.iter().map(|w| w.id).min_by_key(|&id| self.mru.rank(id)) else {
            return false;
        };
        self.touch(id);
        true
    }

    pub fn refresh_self_window_spaces(&mut self) {
        let active = self.active_spaces.clone();
        for window in &mut self.self_windows {
            let window_spaces = spaces::spaces_of_window(window.id);
            let state = space_state(window_spaces.as_deref(), active.as_deref(), true, window.is_minimized, false);
            window.is_on_active_space = state.on_active_space;
        }
    }
}
