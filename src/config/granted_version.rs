// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use super::file::config_path;

const FILE_NAME: &str = "accessibility-granted-version";

/// The app version that last ran with Accessibility permission, kept next to the config file.
pub fn granted_accessibility_version() -> Option<String> {
    let text = fs::read_to_string(config_path().with_file_name(FILE_NAME)).ok()?;
    Some(text.trim().to_string()).filter(|version| !version.is_empty())
}

pub fn remember_granted_accessibility_version(version: &str) {
    if granted_accessibility_version().as_deref() == Some(version) {
        return;
    }
    if let Err(err) = fs::write(config_path().with_file_name(FILE_NAME), version) {
        tracing::warn!(error = %err, "could not remember the version with Accessibility permission");
    }
}
