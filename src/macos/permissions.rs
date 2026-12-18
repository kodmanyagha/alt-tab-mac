// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::Command;

use objc2_core_foundation::{CFBoolean, CFDictionary, CFString, CFType};

use super::bundle;
use super::ffi::ax::{AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt};
use crate::config;
use crate::core::accessibility::{AccessibilityState, accessibility_state};

const TCCUTIL: &str = "/usr/bin/tccutil";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn is_trusted() -> bool {
    // SAFETY: `AXIsProcessTrusted` has no preconditions.
    unsafe { AXIsProcessTrusted() }
}

/// Opens the system "grant Accessibility permission" prompt if permission is missing.
pub fn request() -> bool {
    // SAFETY: `kAXTrustedCheckOptionPrompt` is a non-null CFStringRef constant with the layout of `CFString`.
    let key: &CFString = unsafe { &*(kAXTrustedCheckOptionPrompt as *const CFString) };
    let value: &CFType = CFBoolean::new(true);
    let options = CFDictionary::<CFString, CFType>::from_slices(&[key], &[value]);
    // SAFETY: `options` is a live CFDictionary for the duration of the call.
    unsafe { AXIsProcessTrustedWithOptions(&*options as *const _ as *const std::ffi::c_void) }
}

pub fn state() -> AccessibilityState {
    accessibility_state(is_trusted(), config::granted_accessibility_version().as_deref(), APP_VERSION)
}

/// Called once the permission works, so a later update can tell that it was lost.
pub fn remember_granted() {
    config::remember_granted_accessibility_version(APP_VERSION);
}

/// Removes the app's (stale) entry from the Accessibility list, so it can be granted again. Needs no administrator
/// rights.
pub fn reset() -> bool {
    let result = Command::new(TCCUTIL).args(["reset", "Accessibility", &bundle::identifier()]).status();
    match result {
        Ok(status) if status.success() => true,
        Ok(status) => {
            tracing::error!(%status, "tccutil could not reset the Accessibility permission");
            false
        }
        Err(error) => {
            tracing::error!(%error, "could not run tccutil");
            false
        }
    }
}
