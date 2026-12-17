// SPDX-License-Identifier: GPL-3.0-or-later

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplication, NSScreen, NSWindow, NSWindowCollectionBehavior, NSWindowOrderingMode, NSWindowStyleMask,
    NSWindowTitleVisibility,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::factory::{label, panel, window};

const COLUMNS: usize = 6;
const WINDOW_WIDTH: f64 = 280.0;
const WINDOW_HEIGHT: f64 = 170.0;
const GAP: f64 = 24.0;
const FLOATING_LEVEL: isize = 3;
const MODAL_PANEL_LEVEL: isize = 8;
const STATUS_BAR_LEVEL: isize = 25;
const POP_UP_MENU_LEVEL: isize = 101;

/// Lays the windows out in a grid on the main screen, numbered from 1.
struct Grid {
    origin: NSPoint,
    next: usize,
}

impl Grid {
    fn new(mtm: MainThreadMarker) -> Self {
        let visible = NSScreen::mainScreen(mtm).map(|screen| screen.visibleFrame()).unwrap_or(NSRect::ZERO);
        let top = visible.origin.y + visible.size.height - WINDOW_HEIGHT - GAP;
        Grid { origin: NSPoint::new(visible.origin.x + GAP, top), next: 1 }
    }

    /// The next number and the frame of its cell.
    fn take(&mut self) -> (usize, NSRect) {
        let number = self.next;
        self.next += 1;
        let index = number - 1;
        let x = self.origin.x + (index % COLUMNS) as f64 * (WINDOW_WIDTH + GAP);
        let y = self.origin.y - (index / COLUMNS) as f64 * (WINDOW_HEIGHT + GAP + 28.0);
        (number, NSRect::new(NSPoint::new(x, y), NSSize::new(WINDOW_WIDTH, WINDOW_HEIGHT)))
    }
}

/// Opens every kind of window and returns them; the caller keeps them alive.
pub fn open_all(mtm: MainThreadMarker) -> Vec<Retained<NSWindow>> {
    let mut grid = Grid::new(mtm);
    let mut windows = Vec::new();
    open_standard_windows(mtm, &mut grid, &mut windows);
    open_borderless_windows(mtm, &mut grid, &mut windows);
    open_panels(mtm, &mut grid, &mut windows);
    open_leveled_windows(mtm, &mut grid, &mut windows);
    open_related_windows(mtm, &mut grid, &mut windows);
    open_special_behaviors(mtm, &mut grid, &mut windows);
    open_app_modal_dialog(mtm, &mut grid, &mut windows);
    windows
}

fn add(
    mtm: MainThreadMarker,
    windows: &mut Vec<Retained<NSWindow>>,
    window: Retained<NSWindow>,
    number: usize,
    kind: &str,
) {
    label(mtm, &window, number, kind);
    window.orderFrontRegardless();
    println!("#{number:<2} {kind}");
    windows.push(window);
}

fn titled() -> NSWindowStyleMask {
    NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable
}

fn open_standard_windows(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let (number, frame) = grid.take();
    add(mtm, windows, window(mtm, frame, titled()), number, "Standard window");
    let (number, frame) = grid.take();
    let fixed = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable;
    add(mtm, windows, window(mtm, frame, fixed), number, "Fixed-size window (close button only)");
    let (number, frame) = grid.take();
    let unified = window(mtm, frame, titled() | NSWindowStyleMask::FullSizeContentView);
    unified.setTitlebarAppearsTransparent(true);
    unified.setTitleVisibility(NSWindowTitleVisibility::Hidden);
    add(mtm, windows, unified, number, "Transparent title bar, full-size content");
}

fn open_borderless_windows(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let (number, frame) = grid.take();
    add(mtm, windows, window(mtm, frame, NSWindowStyleMask::Borderless), number, "Borderless, large (self-drawn app)");
    let (number, frame) = grid.take();
    let small = NSRect::new(frame.origin, NSSize::new(160.0, 70.0));
    add(mtm, windows, window(mtm, small, NSWindowStyleMask::Borderless), number, "Borderless, small (widget)");
    let (number, frame) = grid.take();
    let overlay = window(mtm, frame, NSWindowStyleMask::Borderless);
    overlay.setAlphaValue(0.5);
    overlay.setIgnoresMouseEvents(true);
    add(mtm, windows, overlay, number, "Borderless click-through overlay");
}

fn open_panels(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let closable = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable;
    let utility = closable | NSWindowStyleMask::UtilityWindow;
    let (number, frame) = grid.take();
    add(mtm, windows, panel(mtm, frame, closable, false), number, "Panel (dialog style)");
    let (number, frame) = grid.take();
    add(mtm, windows, panel(mtm, frame, utility, true), number, "Utility panel (floating, like Fonts)");
    let (number, frame) = grid.take();
    add(mtm, windows, panel(mtm, frame, utility | NSWindowStyleMask::HUDWindow, true), number, "HUD panel");
    let (number, frame) = grid.take();
    let non_activating = closable | NSWindowStyleMask::NonactivatingPanel;
    add(mtm, windows, panel(mtm, frame, non_activating, true), number, "Non-activating panel");
    let (number, frame) = grid.take();
    let modal_level = panel(mtm, frame, closable, false);
    modal_level.setLevel(MODAL_PANEL_LEVEL);
    add(mtm, windows, modal_level, number, "Panel at modal-panel level (system dialog?)");
    let (number, frame) = grid.take();
    let menu_level = panel(mtm, frame, utility, true);
    menu_level.setLevel(POP_UP_MENU_LEVEL);
    add(mtm, windows, menu_level, number, "Utility panel at pop-up menu level (system floating?)");
}

fn open_leveled_windows(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let (number, frame) = grid.take();
    let on_top = window(mtm, frame, titled());
    on_top.setLevel(FLOATING_LEVEL);
    add(mtm, windows, on_top, number, "Always-on-top window (floating level)");
    let (number, frame) = grid.take();
    let status = window(mtm, frame, titled());
    status.setLevel(STATUS_BAR_LEVEL);
    add(mtm, windows, status, number, "Window at menu bar level");
}

/// A sheet on window #1, a child window of window #2 and two windows in one tab group.
fn open_related_windows(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let (number, frame) = grid.take();
    let sheet = window(mtm, NSRect::new(frame.origin, NSSize::new(240.0, 110.0)), NSWindowStyleMask::Titled);
    label(mtm, &sheet, number, "Sheet on #1 (like Save)");
    println!("#{number:<2} Sheet on #1 (like Save)");
    windows[0].beginSheet_completionHandler(&sheet, None);
    windows.push(sheet);
    let (number, frame) = grid.take();
    let child = window(mtm, frame, titled());
    // SAFETY: Both windows are alive and owned by `windows` for the program's lifetime.
    unsafe { windows[1].addChildWindow_ordered(&child, NSWindowOrderingMode::Above) };
    add(mtm, windows, child, number, "Child window of #2");
    open_tab_group(mtm, grid, windows);
}

fn open_tab_group(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let (first_number, frame) = grid.take();
    let first = window(mtm, frame, titled());
    first.setTabbingIdentifier(&NSString::from_str("window-zoo-tabs"));
    let (second_number, _) = grid.take();
    let second = window(mtm, frame, titled());
    second.setTabbingIdentifier(&NSString::from_str("window-zoo-tabs"));
    label(mtm, &second, second_number, "Tab 2 (same tab group as the other tab)");
    add(mtm, windows, first, first_number, "Tab 1 (same tab group as the other tab)");
    windows[windows.len() - 1].addTabbedWindow_ordered(&second, NSWindowOrderingMode::Above);
    println!("#{second_number:<2} Tab 2 (same tab group as the other tab)");
    windows.push(second);
}

fn open_special_behaviors(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let (number, frame) = grid.take();
    let minimized = window(mtm, frame, titled());
    add(mtm, windows, minimized, number, "Minimized window");
    windows[windows.len() - 1].miniaturize(None);
    let (number, frame) = grid.take();
    let everywhere = window(mtm, frame, titled());
    everywhere.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces);
    add(mtm, windows, everywhere, number, "Shown on all desktops");
    let (number, frame) = grid.take();
    let ignores_cycle = window(mtm, frame, titled());
    ignores_cycle.setCollectionBehavior(NSWindowCollectionBehavior::IgnoresCycle);
    add(mtm, windows, ignores_cycle, number, "Left out of the window cycle (⌘`)");
}

/// Opened last: while it is open the other windows of this program do not take clicks, as with any modal dialog.
fn open_app_modal_dialog(mtm: MainThreadMarker, grid: &mut Grid, windows: &mut Vec<Retained<NSWindow>>) {
    let (number, frame) = grid.take();
    let dialog = panel(mtm, frame, NSWindowStyleMask::Titled, false);
    add(mtm, windows, dialog, number, "App-modal dialog");
    let _session = NSApplication::sharedApplication(mtm).beginModalSessionForWindow(&windows[windows.len() - 1]);
}
