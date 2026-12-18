// SPDX-License-Identifier: GPL-3.0-or-later

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

/// Opens a web address in the default browser.
pub fn open(url: &str) {
    match NSURL::URLWithString(&NSString::from_str(url)) {
        Some(url) => {
            NSWorkspace::sharedWorkspace().openURL(&url);
        }
        None => tracing::error!(url, "invalid link"),
    }
}
