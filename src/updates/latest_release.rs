// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::Command;

use crate::core::version::Version;

pub const RELEASES_URL: &str = "https://github.com/kodmanyagha/alt-tab-mac/releases/latest";

const CURL: &str = "/usr/bin/curl";
const TIMEOUT_SECONDS: &str = "20";
const TAG_PREFIX: &str = "/releases/tag/";

/// Asks GitHub for the newest release. The "latest release" page redirects to the release's tag, so only the redirect
/// address is read: no API, no data about the user. Gives up after 20 seconds without an answer (a network error) and
/// blocks until then, so do not call it on the main thread.
pub fn fetch_latest_version() -> Option<Version> {
    let output = Command::new(CURL)
        .args(["--fail", "--silent", "--show-error", "--max-time", TIMEOUT_SECONDS])
        .args(["--output", "/dev/null", "--write-out", "%{redirect_url}", RELEASES_URL])
        .output();
    let output = match output {
        Ok(output) if output.status.success() => output,
        Ok(output) => {
            tracing::warn!(status = %output.status, stderr = %String::from_utf8_lossy(&output.stderr), "update check failed");
            return None;
        }
        Err(error) => {
            tracing::warn!(%error, "could not run curl for the update check");
            return None;
        }
    };
    tag_of(&String::from_utf8_lossy(&output.stdout))?.parse().ok()
}

/// `https://github.com/<owner>/<repo>/releases/tag/v0.2.3` → `v0.2.3`
fn tag_of(redirect: &str) -> Option<&str> {
    let start = redirect.find(TAG_PREFIX)? + TAG_PREFIX.len();
    Some(redirect[start..].trim()).filter(|tag| !tag.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_is_read_from_the_redirect() {
        let redirect = "https://github.com/kodmanyagha/alt-tab-mac/releases/tag/v0.2.3";
        assert_eq!(tag_of(redirect), Some("v0.2.3"));
    }

    #[test]
    fn missing_redirect_has_no_tag() {
        assert_eq!(tag_of(""), None);
        assert_eq!(tag_of("https://github.com/kodmanyagha/alt-tab-mac/releases"), None);
    }
}
