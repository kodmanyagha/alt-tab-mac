// SPDX-License-Identifier: GPL-3.0-or-later

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

/// A page under System Settings → Privacy & Security.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrivacyPane {
    Accessibility,
    ScreenRecording,
}

impl PrivacyPane {
    fn url(self) -> &'static str {
        match self {
            PrivacyPane::Accessibility => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
            }
            PrivacyPane::ScreenRecording => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
            }
        }
    }
}

/// Opens System Settings at the given privacy page.
pub fn open(pane: PrivacyPane) {
    let Some(url) = NSURL::URLWithString(&NSString::from_str(pane.url())) else {
        tracing::error!(?pane, "invalid System Settings URL");
        return;
    };
    if !NSWorkspace::sharedWorkspace().openURL(&url) {
        tracing::error!(?pane, "could not open System Settings");
    }
}
