// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::core::geometry::Rect;

/// Apps that draw their own window frame (Blackmagic Disk Speed Test, some games and media apps) report the subrole
/// `AXUnknown`. A window at least this large is treated as a standard window; smaller ones are badges and widgets.
const MIN_UNKNOWN_WINDOW_WIDTH: f64 = 200.0;
const MIN_UNKNOWN_WINDOW_HEIGHT: f64 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowKind {
    Standard,
    Dialog,
    ModalDialog,
    FloatingPanel,
    Other,
}

/// Window kind from the AX subrole and modal flag; `frame` (from the window list) decides for windows whose app does
/// not say what they are.
pub fn classify(subrole: Option<&str>, is_modal: bool, frame: Option<&Rect>) -> WindowKind {
    match (subrole, is_modal) {
        (Some("AXStandardWindow") | Some("AXDialog"), true) => WindowKind::ModalDialog,
        (Some("AXStandardWindow"), false) => WindowKind::Standard,
        (Some("AXDialog") | Some("AXSystemDialog"), false) => WindowKind::Dialog,
        (Some("AXFloatingWindow") | Some("AXSystemFloatingWindow"), _) => WindowKind::FloatingPanel,
        (Some("AXUnknown"), false) if frame.is_some_and(is_window_sized) => WindowKind::Standard,
        _ => WindowKind::Other,
    }
}

fn is_window_sized(frame: &Rect) -> bool {
    frame.width >= MIN_UNKNOWN_WINDOW_WIDTH && frame.height >= MIN_UNKNOWN_WINDOW_HEIGHT
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowKinds {
    pub dialogs: bool,
    pub modal_dialogs: bool,
    pub floating_panels: bool,
}

impl Default for WindowKinds {
    fn default() -> Self {
        Self { dialogs: true, modal_dialogs: false, floating_panels: false }
    }
}

impl WindowKinds {
    pub fn allows(&self, kind: WindowKind) -> bool {
        match kind {
            WindowKind::Standard => true,
            WindowKind::Dialog => self.dialogs,
            WindowKind::ModalDialog => self.modal_dialogs,
            WindowKind::FloatingPanel => self.floating_panels,
            WindowKind::Other => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification() {
        assert_eq!(classify(Some("AXStandardWindow"), false, None), WindowKind::Standard);
        assert_eq!(classify(Some("AXDialog"), false, None), WindowKind::Dialog);
        assert_eq!(classify(Some("AXDialog"), true, None), WindowKind::ModalDialog);
        assert_eq!(classify(Some("AXFloatingWindow"), false, None), WindowKind::FloatingPanel);
        assert_eq!(classify(Some("AXUnknown"), false, None), WindowKind::Other);
        assert_eq!(classify(None, false, None), WindowKind::Other);
    }

    #[test]
    fn self_drawn_window_of_normal_size_counts_as_standard() {
        let frame = Rect::new(0.0, 0.0, 640.0, 480.0);
        assert_eq!(classify(Some("AXUnknown"), false, Some(&frame)), WindowKind::Standard);
    }

    #[test]
    fn small_self_drawn_window_stays_hidden() {
        let frame = Rect::new(0.0, 0.0, 180.0, 40.0);
        assert_eq!(classify(Some("AXUnknown"), false, Some(&frame)), WindowKind::Other);
    }

    #[test]
    fn modal_self_drawn_window_stays_hidden() {
        let frame = Rect::new(0.0, 0.0, 640.0, 480.0);
        assert_eq!(classify(Some("AXUnknown"), true, Some(&frame)), WindowKind::Other);
    }

    #[test]
    fn defaults_hide_panels_and_modal_dialogs() {
        let kinds = WindowKinds::default();
        assert!(kinds.allows(WindowKind::Standard), "standard windows are allowed");
        assert!(kinds.allows(WindowKind::Dialog), "dialogs are allowed");
        assert!(!kinds.allows(WindowKind::ModalDialog), "modal dialogs are filtered out");
        assert!(!kinds.allows(WindowKind::FloatingPanel), "floating panels are filtered out");
        assert!(!kinds.allows(WindowKind::Other), "other windows are filtered out");
    }
}
