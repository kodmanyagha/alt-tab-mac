// SPDX-License-Identifier: GPL-3.0-or-later

//! Opens one window of every kind macOS apps create (standard, dialog, panels, borderless, sheet, child, tabs,
//! minimized…). Each title starts with its number and kind, so the switcher's behavior can be checked window by
//! window. Run with `cargo run --example window_zoo`, then `alt-tab-mac --diagnose` shows how macOS reports each one.

mod factory;
mod zoo;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

fn main() {
    let mtm = MainThreadMarker::new().expect("main() runs on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let _windows_kept_alive = zoo::open_all(mtm);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    app.run();
}
