// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::Write;
use std::fs;

use crate::config;
use crate::core::latency::{LatencySummary, format_ms};
use crate::macos::capture;
use crate::macos::{links, os_version, pasteboard, permissions, spaces};

/// Where users report problems; GitHub offers the issue templates there.
const ISSUES_URL: &str = "https://github.com/kodmanyagha/alt-tab-mac/issues/new/choose";

/// Everything a bug report needs about this Mac, as Markdown: versions, permissions, desktops, how fast the panel
/// opens and the settings file. Holds no window titles or other personal data.
pub fn report() -> String {
    let mut text = String::new();
    write_system(&mut text);
    write_permissions(&mut text);
    write_latency(&mut text, crate::controller::latency_summary());
    write_config(&mut text);
    text
}

/// Puts the report on the clipboard.
pub fn copy_report() {
    pasteboard::copy_text(&report());
}

pub fn open_issues() {
    links::open(ISSUES_URL);
}

fn write_system(text: &mut String) {
    let _ = writeln!(text, "- Alt Tab Mac: {} ({})", env!("CARGO_PKG_VERSION"), std::env::consts::ARCH);
    let _ = writeln!(text, "- macOS: {}", os_version::description());
    let desktops = spaces::active_spaces().map_or("unknown".to_string(), |s| s.len().to_string());
    let _ = writeln!(text, "- Displays with an active desktop: {desktops}");
}

fn write_permissions(text: &mut String) {
    let _ = writeln!(text, "- Accessibility: {}", granted(permissions::is_trusted()));
    let _ = writeln!(text, "- Screen Recording: {}", granted(capture::has_permission()));
}

fn write_latency(text: &mut String, latency: Option<LatencySummary>) {
    let _ = writeln!(text, "- Panel latency: {}", latency_text(latency));
}

fn write_config(text: &mut String) {
    let config = fs::read_to_string(config::config_path()).unwrap_or_else(|_| "(no settings file)\n".to_string());
    let _ = write!(text, "\n```toml\n{config}```\n");
}

fn granted(is_granted: bool) -> &'static str {
    if is_granted { "granted" } else { "missing" }
}

fn latency_text(latency: Option<LatencySummary>) -> String {
    match latency {
        Some(s) => format!("median {}, p95 {} ({} presses)", format_ms(s.median), format_ms(s.p95), s.count),
        None => "not measured yet".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn latency_line_shows_median_p95_and_count() {
        let summary =
            LatencySummary { median: Duration::from_micros(800), p95: Duration::from_micros(1500), count: 12 };
        assert_eq!(latency_text(Some(summary)), "median 0.8 ms, p95 1.5 ms (12 presses)");
    }

    #[test]
    fn latency_line_says_when_nothing_was_measured() {
        assert_eq!(latency_text(None), "not measured yet");
    }
}
