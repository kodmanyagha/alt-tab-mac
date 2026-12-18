// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::OnceLock;

use objc2_foundation::NSProcessInfo;

/// Major macOS version (e.g. 14 = Sonoma).
pub fn major() -> isize {
    static CELL: OnceLock<isize> = OnceLock::new();
    *CELL.get_or_init(|| NSProcessInfo::processInfo().operatingSystemVersion().majorVersion)
}

/// The full version for people, e.g. `Version 15.2 (Build 24C101)`.
pub fn description() -> String {
    NSProcessInfo::processInfo().operatingSystemVersionString().to_string()
}

pub fn at_least(major_version: isize) -> bool {
    major() >= major_version
}
