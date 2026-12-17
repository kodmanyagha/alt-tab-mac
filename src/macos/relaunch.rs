// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::{self, Command};

use super::bundle;

/// `$0` is the app bundle, `$1` the pid of this instance. The helper waits until this instance has exited, so two
/// instances never run at the same time.
const REOPEN_SCRIPT: &str = "while kill -0 \"$1\" 2>/dev/null; do sleep 0.2; done; /usr/bin/open \"$0\"";

/// Starts a helper that opens the app again once this instance has quit. The caller must then quit the app.
pub fn schedule_reopen() -> Result<(), String> {
    let app = bundle::app_path().ok_or("the app is not running from an .app bundle")?;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(REOPEN_SCRIPT)
        .arg(&app)
        .arg(process::id().to_string())
        .spawn()
        .map(|_child| ())
        .map_err(|error| format!("could not start the relaunch helper: {error}"))
}
