// SPDX-License-Identifier: GPL-3.0-or-later

mod about;
mod appearance;
mod donations;
mod general;
mod permission_card;
mod permissions;
mod shortcut_card;
mod shortcuts;
mod tab;
mod windows;

pub use permissions::refresh_status as refresh_permission_status;
pub use tab::{TABS, permissions_tab_index};
