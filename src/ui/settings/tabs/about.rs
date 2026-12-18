// SPDX-License-Identifier: GPL-3.0-or-later

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSView;

use super::donations;
use crate::core::latency::format_ms;
use crate::i18n::{Key, Template, t, tf};
use crate::ui::settings::widgets::{fieldset, label, match_heights, note, two_columns, vstack};

pub fn build(mtm: MainThreadMarker) -> Retained<NSView> {
    let app = app_fieldset(mtm);
    let license = license_fieldset(mtm);
    let donations = donations::donations_fieldset(mtm);
    let top = two_columns(mtm, &[&app], &[&license]);
    match_heights(&app, &license);
    Retained::into_super(vstack(mtm, &[&top, &donations], 16.0))
}

fn app_fieldset(mtm: MainThreadMarker) -> Retained<NSView> {
    let version = label(mtm, &tf(Template::Version, env!("CARGO_PKG_VERSION")));
    let description = note(mtm, t(Key::AppDescription));
    let config = note(mtm, &tf(Template::ConfigFile, crate::config::config_path().display()));
    let latency = note(mtm, &latency_text());
    fieldset(mtm, "Alt Tab Mac", &[&version, &description, &latency, &config])
}

fn latency_text() -> String {
    match crate::controller::latency_summary() {
        Some(summary) => tf(Template::PanelLatency, format_ms(summary.median)),
        None => t(Key::PanelLatencyUnknown).to_string(),
    }
}

fn license_fieldset(mtm: MainThreadMarker) -> Retained<NSView> {
    let text = note(mtm, t(Key::LicenseText));
    fieldset(mtm, t(Key::License), &[&text])
}
