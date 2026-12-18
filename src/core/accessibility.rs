// SPDX-License-Identifier: GPL-3.0-or-later

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessibilityState {
    Granted,
    Missing,
    /// The permission was granted to an earlier version. macOS ties it to the app's signature, and without a Developer
    /// ID every release is signed differently, so after an update the switch in System Settings still looks on but no
    /// longer applies.
    LostAfterUpdate,
}

/// `granted_version` is the app version that last ran with the permission.
pub fn accessibility_state(
    is_trusted: bool,
    granted_version: Option<&str>,
    current_version: &str,
) -> AccessibilityState {
    match (is_trusted, granted_version) {
        (true, _) => AccessibilityState::Granted,
        (false, Some(granted)) if granted != current_version => AccessibilityState::LostAfterUpdate,
        (false, _) => AccessibilityState::Missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trusted_app_is_granted_whatever_the_history() {
        assert_eq!(accessibility_state(true, Some("0.2.1"), "0.2.2"), AccessibilityState::Granted);
        assert_eq!(accessibility_state(true, None, "0.2.2"), AccessibilityState::Granted);
    }

    #[test]
    fn untrusted_after_a_version_change_is_lost_after_update() {
        assert_eq!(accessibility_state(false, Some("0.2.1"), "0.2.2"), AccessibilityState::LostAfterUpdate);
    }

    #[test]
    fn untrusted_without_history_or_on_the_same_version_is_missing() {
        assert_eq!(accessibility_state(false, None, "0.2.2"), AccessibilityState::Missing);
        assert_eq!(accessibility_state(false, Some("0.2.2"), "0.2.2"), AccessibilityState::Missing);
    }
}
