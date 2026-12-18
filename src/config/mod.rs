// SPDX-License-Identifier: GPL-3.0-or-later

mod app_config;
mod defaults;
mod file;
pub mod general;
mod granted_version;
pub mod shortcut;

pub use app_config::Config;
pub use file::{config_path, load_or_create, save};
pub use granted_version::{granted_accessibility_version, remember_granted_accessibility_version};
