// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::core::geometry::Rect;

/// Apps that draw their own window frame (Blackmagic Disk Speed Test, some games and media apps) report the subrole
/// `AXUnknown`. A window at least this large is treated as a standard window; smaller ones are badges and widgets.
const MIN_UNKNOWN_WINDOW_WIDTH: f64 = 200.0;
const MIN_UNKNOWN_WINDOW_HEIGHT: f64 = 100.0;
/// A partly transparent frameless window is an overlay (screen dimmers, cursor highlighters), not a window to switch
/// to.
const OPAQUE_ALPHA: f64 = 0.99;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowKind {
    Standard,
    Dialog,
    ModalDialog,
    FloatingPanel,
    /// Not a window: a running Dock app that has no windows, listed as one item so it can be reached as in the system
    /// ⌘Tab.
    AppWithoutWindows,
    Other,
}

/// What the window list (not Accessibility) knows about a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowShape {
    pub frame: Rect,
    pub alpha: f64,
}

impl WindowShape {
    /// Large enough to be a real window and opaque, so not a widget or an overlay.
    fn looks_like_window(&self) -> bool {
        self.frame.width >= MIN_UNKNOWN_WINDOW_WIDTH
            && self.frame.height >= MIN_UNKNOWN_WINDOW_HEIGHT
            && self.alpha >= OPAQUE_ALPHA
    }
}

/// Window kind from the AX subrole and modal flag; `shape` (from the window list) decides for windows whose app does
/// not say what they are.
pub fn classify(subrole: Option<&str>, is_modal: bool, shape: Option<&WindowShape>) -> WindowKind {
    match (subrole, is_modal) {
        (Some("AXStandardWindow") | Some("AXDialog"), true) => WindowKind::ModalDialog,
        (Some("AXStandardWindow"), false) => WindowKind::Standard,
        (Some("AXDialog") | Some("AXSystemDialog"), false) => WindowKind::Dialog,
        (Some("AXFloatingWindow") | Some("AXSystemFloatingWindow"), _) => WindowKind::FloatingPanel,
        (Some("AXUnknown"), false) if shape.is_some_and(WindowShape::looks_like_window) => WindowKind::Standard,
        _ => WindowKind::Other,
    }
}

/// Which window kinds the switcher lists. Dialogs (including the ones that block their main window) are always
/// listed: macOS also reports minimized windows as dialogs. Whether apps without windows are listed is decided by each
/// shortcut's scope; Finder, which almost never quits, is left out of them unless `finder_without_windows` is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowKinds {
    pub floating_panels: bool,
    pub finder_without_windows: bool,
}

impl Default for WindowKinds {
    fn default() -> Self {
        Self { floating_panels: true, finder_without_windows: false }
    }
}

impl WindowKinds {
    pub fn allows(&self, kind: WindowKind) -> bool {
        match kind {
            WindowKind::Standard | WindowKind::Dialog | WindowKind::ModalDialog | WindowKind::AppWithoutWindows => true,
            WindowKind::FloatingPanel => self.floating_panels,
            WindowKind::Other => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(width: f64, height: f64, alpha: f64) -> WindowShape {
        WindowShape { frame: Rect::new(0.0, 0.0, width, height), alpha }
    }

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
        assert_eq!(classify(Some("AXUnknown"), false, Some(&shape(640.0, 480.0, 1.0))), WindowKind::Standard);
    }

    #[test]
    fn small_self_drawn_window_stays_hidden() {
        assert_eq!(classify(Some("AXUnknown"), false, Some(&shape(180.0, 40.0, 1.0))), WindowKind::Other);
    }

    #[test]
    fn modal_self_drawn_window_stays_hidden() {
        assert_eq!(classify(Some("AXUnknown"), true, Some(&shape(640.0, 480.0, 1.0))), WindowKind::Other);
    }

    #[test]
    fn partly_transparent_overlay_stays_hidden() {
        assert_eq!(classify(Some("AXUnknown"), false, Some(&shape(1440.0, 900.0, 0.5))), WindowKind::Other);
    }

    #[test]
    fn defaults_list_dialogs_and_panels() {
        let kinds = WindowKinds::default();
        assert!(kinds.allows(WindowKind::Standard), "standard windows are allowed");
        assert!(kinds.allows(WindowKind::Dialog), "dialogs are always allowed");
        assert!(kinds.allows(WindowKind::ModalDialog), "modal dialogs are always allowed");
        assert!(kinds.allows(WindowKind::FloatingPanel), "floating panels are listed by default");
        assert!(!kinds.allows(WindowKind::Other), "other windows are filtered out");
    }

    #[test]
    fn dialogs_stay_listed_when_panels_are_turned_off() {
        let kinds = WindowKinds { floating_panels: false, ..WindowKinds::default() };
        assert!(kinds.allows(WindowKind::Dialog), "minimized windows report as dialogs and must stay listed");
        assert!(!kinds.allows(WindowKind::FloatingPanel), "the setting hides floating panels");
    }
}
